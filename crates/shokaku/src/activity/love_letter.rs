use crate::{
    login::roster::Roster,
    network::router::{Commander, Ctx, Reply},
    player::gamedata::GameData,
    proto::{Activityinfo, Cs11202, Dropinfo, Sc11003, Sc11200, Sc11203},
};
use prost::Message;
use serde_json::Value;

pub(crate) fn timer_stop(template: &serde_json::Value, now: u32, region: &str) -> Option<u32> {
    let time = template.get("time")?;
    if time.get(0)?.as_str()? != "timer" {
        return None;
    }
    let start = super::permanent::timer_timestamp(time.get(1)?, region)?;
    let stop = super::permanent::timer_timestamp(time.get(2)?, region)?;
    (start <= now && now < stop).then_some(stop)
}

pub(crate) fn project(packet: &mut Sc11200, data: &GameData, now: u32, region: &str) {
    for (id, parent) in data.world_configs("activity_template") {
        if parent["type"].as_u64() == Some(134) {
            if let Some(stop_time) = timer_stop(parent, now, region)
                && !packet.activity_list.iter().any(|info| info.id == id)
            {
                packet.activity_list.push(Activityinfo {
                    id,
                    stop_time,
                    ..Default::default()
                });
            }
            continue;
        }
        if parent["type"].as_u64() != Some(133) {
            continue;
        }
        let Some((child_id, parent_stop, child_stop, group)) = (|| {
            let child = super::operations::number(&parent["config_client"]["sub_act_id"])?;
            let child_stop = timer_stop(data.activity_template(child)?, now, region)?;
            let group = *data.love_letter_characters.keys().find(|&&id| id != 0)?;
            Some((child, timer_stop(parent, now, region)?, child_stop, group))
        })() else {
            continue;
        };
        for (id, stop_time, data1) in [(id, parent_stop, Some(group)), (child_id, child_stop, None)]
        {
            if let Some(info) = packet.activity_list.iter_mut().find(|info| info.id == id) {
                info.stop_time = stop_time;
                if data1.is_some()
                    && !info
                        .data1
                        .is_some_and(|id| data.love_letter_characters.contains_key(&id))
                {
                    info.data1 = data1;
                }
            } else {
                packet.activity_list.push(Activityinfo {
                    id,
                    stop_time,
                    data1,
                    ..Default::default()
                });
            }
        }
    }
}

pub(super) fn accept(
    ctx: &Ctx<'_>,
    commander: Commander,
    req: Cs11202,
    template: &Value,
) -> Option<Reply<Sc11203>> {
    let response = |result| {
        Reply::from(Sc11203 {
            result,
            ..Default::default()
        })
    };
    if req.cmd != 1 {
        return Some(response(1));
    }
    let id = req.activity_id;
    let now = ctx.clock.unix_seconds();
    let data = ctx.gamedata?;
    let snapshot = ctx.snapshot?;
    let profile = Sc11003::decode(snapshot.payload(11003)?).ok()?;
    let snapshot_info = Sc11200::decode(snapshot.payload(11200)?)
        .ok()?
        .activity_list
        .into_iter()
        .find(|info| info.id == id);
    let item = crate::player::gamedata::list_entry(&template["config_data"], 1)
        .and_then(|row| crate::player::gamedata::list_entry(row, 1))
        .and_then(super::operations::number);
    let persisted = ctx.player_state?.write(Some(commander.0), |doc| {
        let region = &doc.region;
        let scheduled = timer_stop(template, now, region);
        let mut info = snapshot_info
            .filter(|info| info.stop_time == 0 || now < info.stop_time)
            .or_else(|| {
                scheduled.map(|stop_time| Activityinfo {
                    id,
                    stop_time,
                    ..Default::default()
                })
            })
            .ok_or(1u32)?;
        let level = doc
            .gm
            .as_ref()
            .and_then(|gm| gm.commander_level)
            .unwrap_or(profile.level);
        if template["config_id"]
            .as_u64()
            .is_none_or(|min| u64::from(level) < min)
            || doc
                .random_flagship
                .as_ref()
                .is_some_and(|setting| setting.enabled)
            || info.data1.unwrap_or_default() != 0
            || doc
                .activity_permanent
                .as_ref()
                .and_then(|state| state.operation_info(id))
                .and_then(|saved| saved.data1)
                .unwrap_or_default()
                != 0
        {
            return Err(1);
        }
        let ship_id = doc
            .main_tutorial
            .as_ref()
            .and_then(|state| state.secretaries.first())
            .map(|secretary| secretary.ship_id)
            .or_else(|| profile.character.first().map(|character| character.key))
            .ok_or(22u32)?;
        let ship = Roster::new(snapshot, ctx.grant, doc)
            .with_ship_index()
            .ship(ship_id)
            .ok_or(22u32)?;
        let group = data
            .ship_template(ship.template_id)
            .map(|ship| ship.group_type)
            .filter(|group| data.love_letter_characters.contains_key(group))
            .ok_or(22u32)?;
        let item = item.filter(|&item| item != 0).ok_or(1u32)?;
        let counts = doc
            .mailbox
            .get_or_insert_with(Default::default)
            .send_rewards(
                now,
                "新春の想い",
                vec![Dropinfo {
                    r#type: 19,
                    id: item,
                    number: group,
                }],
            )
            .ok_or(1u32)?;
        info.data1 = Some(1);
        doc.activity_permanent
            .get_or_insert_with(Default::default)
            .operation_activities
            .insert(id, info.encode_to_vec());
        Ok(counts)
    })?;
    Some(match persisted {
        Ok(counts) => response(0).with_push(30001, &counts),
        Err(crate::player::store::StoreError::Rejected(result)) => response(result),
        Err(crate::player::store::StoreError::Persist(_)) => response(1),
    })
}
