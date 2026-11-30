use super::{permanent::PermanentState, vote_packets};
use crate::{
    inventory::ledger::{Drop, DropKind, Inventory},
    network::router::{Commander, Ctx, Reply},
    player::document::PlayerDocument,
    proto::{
        Activityinfo, Cs11202, Cs12002, Dropinfo, Sc11200, Sc11201, Sc11203, Sc12042, Shipinfo,
    },
};
use prost::Message;
use serde_json::Value;

mod exchange;
mod expedition;

pub(crate) use exchange::add_meta_activity;

const BUILD_POOL: u32 = 1;
const LOGIN_SIGN: u32 = 3;
const VOTE: u32 = 19;
const CRUISE: u32 = 54;
const INSTAGRAM: u32 = 60;
const EXPEDITION: u32 = 73;
const FEAST: u32 = 104;
const MANUAL_SIGN: u32 = 109;

pub(super) fn number(value: &Value) -> Option<u32> {
    u32::try_from(value.as_u64()?).ok()
}

pub(super) fn snapshot_inventory(ctx: &Ctx<'_>) -> Option<Inventory> {
    let snapshot = ctx.snapshot?;
    Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)
}

pub(super) fn parse_drop(row: &Value) -> Option<Dropinfo> {
    Some(Dropinfo {
        r#type: number(row.get(0)?)?,
        id: number(row.get(1)?)?,
        number: number(row.get(2)?)?,
    })
}

pub(crate) fn grant(
    ctx: &Ctx<'_>,
    doc: &mut PlayerDocument,
    inventory: Option<&Inventory>,
    awards: &[Dropinfo],
) -> Result<Vec<Shipinfo>, ()> {
    let mut drops = Vec::new();
    let mut ships = Vec::new();
    for award in awards {
        let id = award.id;
        let count = award.number;
        if count == 0 || id == 0 {
            return Err(());
        }
        match award.r#type {
            1 | 2 => drops.push(Drop {
                kind: DropKind::from_lua(award.r#type),
                id,
                count: u64::from(count),
            }),
            3 => {
                crate::ship::dockyard::adjust_equipment(doc, id, i64::from(count)).ok_or(())?;
            }
            4 => ships.extend(grant_reward_ships(ctx, doc, id, count)?),
            9 => {
                ctx.gamedata.ok_or(())?.equip_skin_template(id).ok_or(())?;
                crate::ship::dockyard::adjust_equip_skin(doc, id, i64::from(count)).ok_or(())?;
            }
            8 => {
                let data = ctx.gamedata.ok_or(())?;
                let row = data
                    .world_config("item_virtual_data_statistics", id)
                    .ok_or(())?;
                let activity = row
                    .get("link_id")
                    .and_then(number)
                    .filter(|&id| id != 0)
                    .ok_or(())?;
                if row.get("virtual_type").and_then(number) != Some(11)
                    || data
                        .activity_template(activity)
                        .and_then(|row| row.get("type"))
                        .and_then(number)
                        != Some(64)
                {
                    return Err(());
                }
                let balance = doc.shop_activity_points.entry(activity).or_default();
                *balance = balance.checked_add(count).ok_or(())?;
            }
            _ => return Err(()),
        }
    }
    if !drops.is_empty() {
        doc.inventory = Some(
            inventory
                .ok_or(())?
                .grant(&doc.inventory.clone().unwrap_or_default(), &drops)
                .map_err(|_| ())?,
        );
    }
    Ok(ships)
}

pub(crate) fn grant_reward_ships(
    ctx: &Ctx<'_>,
    doc: &mut PlayerDocument,
    id: u32,
    count: u32,
) -> Result<Vec<Shipinfo>, ()> {
    if id == 0 || !(1..=100).contains(&count) {
        return Err(());
    }
    let mut ships = Vec::new();
    let data = ctx.gamedata.ok_or(())?;
    let snapshot = ctx.snapshot.ok_or(())?;
    for _ in 0..count {
        let next = crate::login::roster::Roster::new(snapshot, ctx.grant, doc)
            .owned_ids()
            .iter()
            .chain(snapshot.owned_ship_ids())
            .chain(&doc.retired_ships)
            .chain(&doc.ship_advancement_removed)
            .max()
            .copied()
            .unwrap_or_default()
            .checked_add(1)
            .ok_or(())?;
        let template = data.ship_template(id).ok_or(())?;
        let mut ship = crate::shop::protocols::build_ship(
            data,
            id,
            next.max(template.group_type),
            ctx.clock.unix_seconds(),
        )
        .ok_or(())?;
        if data.is_meta(ship.template_id) {
            for skill in &mut ship.skill_id_list {
                skill.skill_lv = if data.meta_skill_task(skill.skill_id, 1).is_some() {
                    0
                } else {
                    1
                };
            }
        }
        if doc
            .support_shop
            .as_ref()
            .is_some_and(|shop| shop.ships.len() >= 4096)
        {
            return Err(());
        }
        doc.support_shop
            .get_or_insert_with(Default::default)
            .ships
            .insert(ship.id, ship.encode_to_vec());
        ships.push(ship);
    }
    Ok(ships)
}

pub(crate) fn with_ships<M>(reply: Reply<M>, ships: Vec<Shipinfo>) -> Reply<M> {
    if ships.is_empty() {
        reply
    } else {
        reply.with_push(12042, &Sc12042 { ship_list: ships })
    }
}

impl PermanentState {
    pub(crate) fn project_operations(&self, activities: &mut [Activityinfo]) {
        for info in activities {
            if let Some(saved) = self.operation_info(info.id) {
                info.data1 = saved.data1;
                info.data2 = saved.data2;
                info.data3 = saved.data3;
                info.data4 = saved.data4;
                info.data1_list = saved.data1_list;
                info.data2_list = saved.data2_list;
            }
        }
    }

    pub(crate) fn operation_info(&self, id: u32) -> Option<Activityinfo> {
        Activityinfo::decode(self.operation_activities.get(&id)?.as_slice()).ok()
    }

    pub(super) fn active_operation(
        &self,
        id: u32,
        now: u32,
        default_info: impl FnOnce() -> Option<Activityinfo>,
    ) -> Option<Activityinfo> {
        let base = self
            .rerun_activities
            .get(&id)
            .or_else(|| self.fleets.get(&id).filter(|_| self.running.contains(&id)))
            .and_then(|bytes| Activityinfo::decode(bytes.as_slice()).ok())
            .or_else(default_info)
            .filter(|info| {
                !self.finished.contains(&id) && (info.stop_time == 0 || now < info.stop_time)
            })?;
        let Some(mut info) = self.operation_info(id) else {
            return Some(base);
        };
        info.stop_time = base.stop_time;
        info.group_list = base.group_list;
        Some(info)
    }
}

pub(super) fn activity_start(template: &Value, region: &str) -> Option<u32> {
    let time = template.get("time")?;
    let start = if time.get(0).and_then(Value::as_str) == Some("timer") {
        time.get(1)?
    } else {
        time.get(0)?
    };
    super::permanent::timer_timestamp(start, region)
}

pub(super) fn local_day(timestamp: u32, region: &str) -> u32 {
    let offset = match region {
        "JP" | "KR" => 9,
        "CN" | "TW" => 8,
        "EN" => -7,
        _ => 0,
    };
    (i64::from(timestamp) + offset * 3600)
        .div_euclid(86400)
        .max(0) as u32
}

pub(super) fn route(ctx: &Ctx<'_>, commander: Commander, req: Cs11202) -> Option<Reply<Sc11203>> {
    let failed = Sc11203 {
        result: 1,
        ..Default::default()
    };
    let Some(data) = ctx.gamedata else {
        return Some(failed.into());
    };
    let Some(template) = data.activity_template(req.activity_id) else {
        return Some(failed.into());
    };
    let Some(kind) = template.get("type").and_then(number) else {
        return Some(failed.into());
    };
    if kind == FEAST {
        let enter = req.cmd == 1
            && ctx.player_state.is_some_and(|state| {
                state
                    .read(Some(commander.0), |doc| {
                        feast_entry_open(template, &doc.region, ctx.clock.unix_seconds())
                    })
                    .unwrap_or(false)
            });
        return Some(if enter { Sc11203::default() } else { failed }.into());
    }
    if kind == super::boss_rush::TYPE {
        return super::boss_rush::trace(ctx, commander, req, template).map(Into::into);
    }
    if kind == 134 {
        return super::love_letter::accept(ctx, commander, req, template);
    }
    if !matches!(
        kind,
        BUILD_POOL
            | LOGIN_SIGN
            | VOTE
            | CRUISE
            | INSTAGRAM
            | EXPEDITION
            | MANUAL_SIGN
            | exchange::COUPON
    ) && !exchange::is_meta_shop(template)
    {
        return Some(failed.into());
    }

    let now = ctx.clock.unix_seconds();
    let snapshot_info = ctx
        .snapshot
        .and_then(|snapshot| snapshot.payload(11200))
        .and_then(|bytes| Sc11200::decode(bytes).ok())
        .and_then(|packet| {
            packet
                .activity_list
                .into_iter()
                .find(|info| info.id == req.activity_id)
        });
    let default_info =
        || snapshot_info.or_else(|| exchange::default_meta_activity(data, req.activity_id));
    if kind == INSTAGRAM {
        if req.cmd != 6 {
            return Some(failed.into());
        }
        let number = ctx.player_state?.read(Some(commander.0), |doc| {
            doc.activity_permanent
                .as_ref()
                .unwrap_or(&PermanentState::default())
                .active_operation(req.activity_id, now, default_info)
                .map(|activity| activity.data1_list)
        })?;
        return Some(
            number
                .map_or(failed, |number| Sc11203 {
                    number,
                    ..Default::default()
                })
                .into(),
        );
    }
    if kind == BUILD_POOL && req.cmd == 1 {
        let Some(id) = template.get("config_id").and_then(number) else {
            return Some(failed.into());
        };
        let count = req.arg1.unwrap_or_default();
        let built = crate::ship::build_retire::build_event_pool(
            ctx,
            commander,
            Cs12002 {
                id,
                count,
                costtype: req.arg2.unwrap_or_default(),
            },
            |doc| {
                let permanent = doc.activity_permanent.get_or_insert_with(Default::default);
                let mut info = permanent
                    .active_operation(req.activity_id, now, default_info)
                    .ok_or(())?;
                info.data1 = Some(
                    info.data1
                        .unwrap_or_default()
                        .checked_add(count)
                        .ok_or(())?,
                );
                permanent
                    .operation_activities
                    .insert(req.activity_id, info.encode_to_vec());
                Ok(())
            },
        )?;
        return Some(
            Sc11203 {
                result: built.result,
                build: built.build_info,
                ..Default::default()
            }
            .into(),
        );
    }
    let inventory = snapshot_inventory(ctx);
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let permanent = doc.activity_permanent.get_or_insert_with(Default::default);
        let mut info = permanent
            .active_operation(req.activity_id, now, default_info)
            .ok_or(())?;
        let mut reply = Sc11203::default();
        match kind {
            CRUISE if req.cmd == 1 => return claim_cruise(ctx, doc, info, inventory.as_ref()),
            LOGIN_SIGN if req.cmd == 1 => {
                let config = template.get("config_id").and_then(number).ok_or(())?;
                let days = data
                    .world_config("activity_7_day_sign", config)
                    .and_then(|row| row.get("front_drops"))
                    .ok_or(())?;
                if info.data2.is_some_and(|last| {
                    last != 0 && local_day(last, &doc.region) >= local_day(now, &doc.region)
                }) {
                    return Err(());
                }
                let received = info.data1.unwrap_or_default();
                let award = days.get(received as usize).and_then(parse_drop).ok_or(())?;
                info.data1 = Some(received + 1);
                info.data2 = Some(now);
                reply.award_list.push(award);
            }
            BUILD_POOL if req.cmd == 2 => {
                let row = data
                    .world_config("ship_data_create_exchange", req.activity_id)
                    .ok_or(())?;
                let cost = row
                    .get("exchange_request")
                    .and_then(number)
                    .filter(|&cost| cost > 0)
                    .ok_or(())?;
                let limit = row
                    .get("exchange_available_times")
                    .and_then(number)
                    .ok_or(())?;
                let exchanged = info.data2.unwrap_or_default();
                if exchanged >= limit || info.data1.unwrap_or_default() / cost <= exchanged {
                    return Err(());
                }
                let ship = row
                    .get("exchange_ship_id")
                    .and_then(|ships| ships.get(0))
                    .and_then(number)
                    .ok_or(())?;
                info.data2 = Some(exchanged + 1);
                reply.award_list.push(Dropinfo {
                    r#type: 4,
                    id: ship,
                    number: 1,
                });
            }
            MANUAL_SIGN => {
                let rewards = data
                    .world_config("activity_event_sign", req.activity_id)
                    .and_then(|row| row["drop_display"].as_array())
                    .ok_or(())?;
                let start = activity_start(template, &doc.region)
                    .or_else(|| {
                        permanent
                            .rerun_activities
                            .contains_key(&req.activity_id)
                            .then(|| {
                                data.activity_rerun_timers()
                                    .find(|(id, _)| *id == permanent.rerun_timer_id)
                            })
                            .flatten()
                            .and_then(|(_, row)| {
                                super::permanent::timer_timestamp(
                                    row.get("timer")?.get(1)?,
                                    &doc.region,
                                )
                            })
                    })
                    .unwrap_or(now);
                let day = local_day(now, &doc.region)
                    .checked_sub(local_day(start, &doc.region))
                    .ok_or(())?
                    + 1;
                if now < start {
                    return Err(());
                }
                reply.award_list = manual_sign(&mut info, &req, day, rewards)?;
            }
            EXPEDITION => expedition::operate(
                |table, id| data.world_config(table, id),
                template,
                &mut info,
                &req,
                &mut reply,
            )?,
            VOTE => vote_packets::cast(data, template, permanent, &mut info, &req)?,
            exchange::COUPON => {
                reply.award_list =
                    exchange::coupon(ctx, doc, inventory.as_ref().ok_or(())?, &mut info, &req)?;
            }
            exchange::SELECTABLE_SHOP => {
                reply.award_list =
                    exchange::meta(ctx, doc, inventory.as_ref().ok_or(())?, &mut info, &req)?;
            }
            _ => return Err(()),
        }
        doc.activity_permanent
            .get_or_insert_with(Default::default)
            .operation_activities
            .insert(req.activity_id, info.encode_to_vec());
        let ships = if kind == exchange::COUPON {
            Vec::new()
        } else {
            grant(ctx, doc, inventory.as_ref(), &reply.award_list)?
        };
        let mut response = with_ships(Reply::from(reply), ships);
        if kind == EXPEDITION {
            response = response.with_push(
                11201,
                &Sc11201 {
                    activity_info: info,
                },
            );
        }
        Ok::<_, ()>(response)
    })?;
    Some(result.unwrap_or_else(|_| failed.into()))
}

fn claim_cruise(
    ctx: &Ctx<'_>,
    doc: &mut PlayerDocument,
    mut info: Activityinfo,
    inventory: Option<&Inventory>,
) -> Result<Reply<Sc11203>, ()> {
    let data = ctx.gamedata.ok_or(())?;
    let pass = data
        .world_config("battlepass_event_pt", info.id)
        .ok_or(())?;
    let mut charged = doc
        .charge_state
        .as_ref()
        .and_then(|charge| charge.passes.get(&info.id))
        .and_then(|bytes| Activityinfo::decode(bytes.as_slice()).ok());
    let base = info.data1.unwrap_or_default();
    let points = base
        .max(
            charged
                .as_ref()
                .and_then(|row| row.data1)
                .unwrap_or_default(),
        )
        .saturating_add(
            doc.shop_activity_points
                .get(&info.id)
                .copied()
                .unwrap_or_default(),
        );
    let paid = charged.as_ref().map_or(info.data2, |row| row.data2) == Some(1);
    let mut awards = Vec::new();
    for (track, records) in [
        ("award", &mut info.data1_list),
        ("award_pay", &mut info.data2_list),
    ] {
        if track == "award_pay" {
            if !paid {
                continue;
            }
            if let Some(row) = charged.as_mut() {
                *records = row.data2_list.clone();
            }
        }
        for (index, target) in pass["target"].as_array().ok_or(())?.iter().enumerate() {
            let target = number(target).ok_or(())?;
            if target > points || records.contains(&target) {
                continue;
            }
            let id = pass[track].get(index).and_then(number).ok_or(())?;
            let row = data.world_config("battlepass_event_award", id).ok_or(())?;
            awards.push(parse_drop(&row["drop_client"]).ok_or(())?);
            records.push(target);
        }
    }
    if awards.is_empty() {
        return Ok(Sc11203::default().into());
    }
    let mut ordinary = Vec::new();
    for award in &awards {
        match award.r#type {
            7 => {
                doc.gm
                    .get_or_insert_with(Default::default)
                    .skins
                    .insert(award.id);
            }
            31 => {
                doc.charge_state
                    .get_or_insert_with(Default::default)
                    .combat_ui
                    .insert(award.id);
            }
            _ => ordinary.push(award.clone()),
        }
    }
    let ships = grant(ctx, doc, inventory, &ordinary)?;
    if let Some(mut row) = charged {
        row.data2_list.clone_from(&info.data2_list);
        doc.charge_state
            .as_mut()
            .ok_or(())?
            .passes
            .insert(info.id, row.encode_to_vec());
    }
    doc.activity_permanent
        .get_or_insert_with(Default::default)
        .operation_activities
        .insert(info.id, info.encode_to_vec());
    Ok(with_ships(
        Sc11203 {
            award_list: awards,
            ..Default::default()
        }
        .into(),
        ships,
    ))
}

fn feast_entry_open(template: &Value, region: &str, now: u32) -> bool {
    let time = &template["time"];
    if time.as_str() == Some("always") {
        return true;
    }
    let Some(times) = time.as_array() else {
        return false;
    };
    let window = if times.first().and_then(Value::as_str) == Some("timer") {
        &times[1..]
    } else {
        times.as_slice()
    };
    let [start, end] = window else {
        return false;
    };
    super::permanent::timer_timestamp(start, region)
        .zip(super::permanent::timer_timestamp(end, region))
        .is_some_and(|(start, end)| (start..end).contains(&now))
}

fn manual_sign(
    info: &mut Activityinfo,
    req: &Cs11202,
    day: u32,
    rewards: &[Value],
) -> Result<Vec<Dropinfo>, ()> {
    match req.cmd {
        1 if !info.data1_list.contains(&day) && info.data1_list.len() < rewards.len() => {
            info.data1_list.push(day);
            info.data1 = Some(info.data1_list.len() as u32);
            Ok(Vec::new())
        }
        2 => {
            let claimed = info.data2_list.iter().copied().max().unwrap_or_default();
            let available = info.data1_list.len().min(rewards.len()) as u32;
            let expected = (claimed.saturating_add(1)..=available).collect::<Vec<_>>();
            if expected.is_empty() || req.arg_list != expected {
                return Err(());
            }
            let drops = expected
                .iter()
                .map(|index| {
                    let row = &rewards[*index as usize - 1];
                    if row.as_array().is_some_and(Vec::is_empty) {
                        Ok(None)
                    } else {
                        parse_drop(row).map(Some).ok_or(())
                    }
                })
                .collect::<Result<Vec<_>, _>>()?;
            info.data2_list.extend(expected);
            info.data2 = Some(info.data2_list.len() as u32);
            Ok(drops.into_iter().flatten().collect())
        }
        _ => Err(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manual_sign_claims_earned_indices_once_and_projects_both_lists() {
        let mut info = Activityinfo {
            id: 42,
            ..Default::default()
        };
        let rewards = [
            serde_json::json!([2, 54016, 5]),
            serde_json::json!([2, 54051, 1]),
        ];
        let sign = Cs11202 {
            cmd: 1,
            ..Default::default()
        };
        assert!(
            manual_sign(&mut info, &sign, 3, &rewards)
                .unwrap()
                .is_empty()
        );
        assert!(manual_sign(&mut info, &sign, 3, &rewards).is_err());
        let mut claim = Cs11202 {
            cmd: 2,
            arg_list: vec![2],
            ..Default::default()
        };
        assert!(manual_sign(&mut info, &claim, 3, &rewards).is_err());
        claim.arg_list = vec![1];
        let awards = manual_sign(&mut info, &claim, 3, &rewards).unwrap();
        assert_eq!(
            awards,
            vec![Dropinfo {
                r#type: 2,
                id: 54016,
                number: 5
            }]
        );
        assert!(manual_sign(&mut info, &claim, 3, &rewards).is_err());

        let mut state = PermanentState::default();
        state.operation_activities.insert(42, info.encode_to_vec());
        let state: PermanentState =
            serde_json::from_slice(&serde_json::to_vec(&state).unwrap()).unwrap();
        let mut login = [Activityinfo {
            id: 42,
            stop_time: 1000,
            ..Default::default()
        }];
        state.project_operations(&mut login);
        assert_eq!(login[0].data1_list, [3]);
        assert_eq!(login[0].data2_list, [1]);
        assert_eq!(login[0].stop_time, 1000);
    }
}
