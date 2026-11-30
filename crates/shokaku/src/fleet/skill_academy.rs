use crate::{network::router::Ctx, proto::*};
use prost::Message;
use serde_json::Value;

pub(crate) fn server_day(now: u32, region: crate::login::Region) -> u32 {
    now.saturating_sub(crate::login::monday_reference(region)) / 86_400
}

pub(crate) fn project_missing_skills(
    bytes: &[u8],
    data: &crate::player::gamedata::GameData,
) -> Option<Vec<u8>> {
    let mut wire = crate::wire::WireMessage::parse(bytes)?;
    let Some(template) = wire
        .last_varint(2)
        .and_then(|id| data.ship_template(id as u32))
    else {
        return Some(bytes.to_vec());
    };
    let unlocked = data.ship_trans(template.group_type).and_then(|trans| {
        wire.repeated(9)
            .filter_map(|entry| crate::wire::WireMessage::parse(entry.as_bytes()?))
            .any(|entry| entry.last_varint(1) == Some(u64::from(trans.skill_id)))
            .then(|| data.transform_template(trans.skill_id))
            .flatten()
            .map(|node| node.skill_id)
    });
    let mut known: std::collections::BTreeSet<_> = wire
        .repeated(10)
        .filter_map(|entry| crate::wire::WireMessage::parse(entry.as_bytes()?)?.last_varint(1))
        .collect();
    for id in template
        .buff_list_display
        .iter()
        .copied()
        .filter(|id| *id != 0 && (template.buff_list.contains(id) || unlocked == Some(*id)))
    {
        if known.insert(u64::from(id)) {
            wire.fields.push(crate::wire::WireField {
                tag: 10,
                value: crate::wire::WireValue::LengthDelimited(
                    crate::proto::Shipskill {
                        skill_id: id,
                        skill_lv: 1,
                        skill_exp: 0,
                    }
                    .encode_to_vec(),
                ),
            });
        }
    }
    Some(wire.encode())
}

fn buff_quick_finish_count(
    activity: &Value,
    buffs: &std::collections::BTreeMap<u32, Value>,
) -> Option<u32> {
    if activity.get("type").and_then(Value::as_u64) != Some(30) {
        return None;
    }
    let config_id = activity
        .get("config_id")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let ids: Vec<u32> = if config_id != 0 {
        u32::try_from(config_id).ok().into_iter().collect()
    } else {
        activity
            .get("config_data")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_u64)
            .filter_map(|id| u32::try_from(id).ok())
            .collect()
    };
    ids.into_iter()
        .filter_map(|id| buffs.get(&id))
        .filter(|row| row.get("benefit_type").and_then(Value::as_str) == Some("skill_learn_time"))
        .find_map(|row| {
            let effect = row.get("benefit_effect")?;
            effect
                .as_str()
                .and_then(|s| s.parse::<u32>().ok())
                .or_else(|| effect.as_u64().and_then(|n| u32::try_from(n).ok()))
        })
}

pub(super) fn quick_finish_limit(ctx: &Ctx<'_>, now: u32) -> u32 {
    let Some(data) = ctx.gamedata else {
        return 0;
    };
    let Some(buffs) = data.world_table("benefit_buff_template") else {
        return 0;
    };
    let Some(activities) = ctx
        .snapshot
        .and_then(|snapshot| snapshot.payload(11200))
        .and_then(|payload| Sc11200::decode(payload).ok())
    else {
        return 0;
    };
    activities
        .activity_list
        .iter()
        .filter(|activity| activity.stop_time == 0 || activity.stop_time > now)
        .filter_map(|activity| data.activity_template(activity.id))
        .find_map(|activity| buff_quick_finish_count(activity, buffs))
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn activity_buffs_determine_quick_finish_allowance() {
        let buffs = [
            (
                103,
                serde_json::json!({"benefit_type":"skill_learn_time", "benefit_effect":"10"}),
            ),
            (
                104,
                serde_json::json!({"benefit_type":"other", "benefit_effect":"20"}),
            ),
        ]
        .into_iter()
        .collect();
        assert_eq!(
            buff_quick_finish_count(&serde_json::json!({"type":30,"config_id":103}), &buffs),
            Some(10)
        );
        assert_eq!(
            buff_quick_finish_count(
                &serde_json::json!({"type":30,"config_id":0,"config_data":[103,104]}),
                &buffs
            ),
            Some(10)
        );
        assert_eq!(
            buff_quick_finish_count(&serde_json::json!({"type":1,"config_id":103}), &buffs),
            None
        );
    }
}
