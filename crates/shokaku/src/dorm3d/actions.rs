use crate::{
    inventory::ledger::{Cost, DropKind, Inventory},
    network::router::{Commander, Ctx, Reply},
    packet::Packet,
    player::{document::Dorm3dState, store::StoreError},
    proto::*,
};
use prost::Message;
use serde_json::Value;
use shokaku_core::proto::{ApartmentIns, ApartmentRoom, ApartmentShip};
use std::collections::{BTreeMap, BTreeSet};

macro_rules! packet {
    ($name:ident, $request:ty, $response:ty, $id:expr) => {
        pub struct $name;
        impl Packet for $name {
            const REQUEST: u16 = $id;
            const RESPONSE: u16 = $id + 1;
            type Request = $request;
            type Response = $response;
        }
    };
}
packet!(RoomUnlock, Cs28001, Sc28002, 28001);
packet!(TriggerFavor, Cs28003, Sc28004, 28003);
packet!(LevelUp, Cs28005, Sc28006, 28005);
packet!(ReplaceFurniture, Cs28007, Sc28008, 28007);
packet!(GiveGift, Cs28009, Sc28010, 28009);

fn table<'a>(ctx: &'a Ctx<'_>, name: &str, id: u32) -> Option<&'a Value> {
    ctx.gamedata?.dorm3d(name, id)
}
fn number(row: &Value, key: &str) -> Option<u32> {
    row.get(key)?.as_u64().and_then(|v| u32::try_from(v).ok())
}
fn list(value: &Value) -> Option<Vec<&Value>> {
    if let Some(values) = value.as_array() {
        return Some(values.iter().collect());
    }
    let mut values = value
        .as_object()?
        .iter()
        .map(|(key, value)| Some((key.parse::<usize>().ok()?, value)))
        .collect::<Option<Vec<_>>>()?;
    values.sort_unstable_by_key(|(key, _)| *key);
    Some(values.into_iter().map(|(_, value)| value).collect())
}
fn costs(row: &Value, key: &str) -> Option<Vec<Cost>> {
    list(row.get(key)?)?
        .into_iter()
        .map(|entry| {
            let values = list(entry)?;
            Some(Cost {
                kind: DropKind::from_lua(u32::try_from(values.first()?.as_u64()?).ok()?),
                id: u32::try_from(values.get(1)?.as_u64()?).ok()?,
                count: values.get(2)?.as_u64()?,
            })
        })
        .collect()
}
fn inventory(
    ctx: &Ctx<'_>,
    commander: u32,
    _doc: &crate::player::document::PlayerDocument,
) -> Option<Inventory> {
    let snapshot = ctx.snapshot?;
    let resources = snapshot.frame(11003)?.payload.as_slice();
    let items = snapshot.frame(15001)?.payload.as_slice();
    let base = Inventory::from_login(resources, items)?;
    let _ = commander;
    Some(base)
}
fn decode<T: Message + Default>(bytes: Option<&Vec<u8>>) -> Option<T> {
    T::decode(bytes?.as_slice()).ok()
}
pub(crate) fn owned_ship(ctx: &Ctx<'_>, state: &Dorm3dState, group: u32) -> Option<ApartmentShip> {
    decode(state.ships.get(&group)).or_else(|| {
        ctx.snapshot
            .and_then(|snapshot| snapshot.frame(28000))
            .and_then(|frame| Sc28000::decode(frame.payload.as_slice()).ok())
            .and_then(|snapshot| {
                snapshot
                    .ships
                    .into_iter()
                    .find(|ship| ship.ship_group == group)
            })
    })
}
fn owned_room(ctx: &Ctx<'_>, state: &Dorm3dState, id: u32) -> Option<ApartmentRoom> {
    decode(state.rooms.get(&id)).or_else(|| {
        ctx.snapshot
            .and_then(|snapshot| snapshot.frame(28000))
            .and_then(|frame| Sc28000::decode(frame.payload.as_slice()).ok())
            .and_then(|snapshot| snapshot.rooms.into_iter().find(|room| room.id == id))
    })
}

fn favor_total(ctx: &Ctx<'_>, ship: &ApartmentShip) -> Option<(u32, u32)> {
    let rows = ctx.gamedata?.dorm3d_rows("favor")?;
    let max_level = ctx.gamedata?.dorm3d_setting("favor_level")?;
    let mut total = 0u32;
    let mut current = 0u32;
    for row in rows
        .values()
        .filter(|r| number(r, "char_id") == Some(ship.ship_group))
    {
        let level = number(row, "level")?;
        let exp = number(row, "favor_exp")?;
        if level <= ship.favor_lv {
            total = total.checked_add(exp)?;
        }
        if level <= max_level {
            current = current.checked_add(exp)?;
        }
    }
    Some((total.checked_add(ship.favor_exp)?, current))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum FavorMode {
    Trigger,
    Gift,
}

pub(crate) fn apply_favor(
    ctx: &Ctx<'_>,
    state: &mut Dorm3dState,
    ship: &mut ApartmentShip,
    trigger_id: u32,
    count: u32,
    now: u32,
    mode: FavorMode,
) -> Result<(), ()> {
    let trigger = table(ctx, "favor_trigger", trigger_id).ok_or(())?;
    let repeated = number(trigger, "is_repeat").unwrap_or(0) != 0;
    if mode == FavorMode::Trigger && !repeated && ship.regular_trigger.contains(&trigger_id) {
        return Err(());
    }
    let (favor, max_favor) = favor_total(ctx, ship).ok_or(())?;
    let vigor = if favor < max_favor {
        number(trigger, "is_daily_max")
            .ok_or(())?
            .checked_mul(count)
            .ok_or(())?
    } else {
        0
    };
    let day = now.saturating_add(8 * 60 * 60) / 86_400;
    if state.daily_vigor_day == 0 {
        state.daily_vigor_day = day;
        state.daily_vigor_used = ctx
            .snapshot
            .and_then(|snapshot| snapshot.frame(28000))
            .and_then(|frame| Sc28000::decode(frame.payload.as_slice()).ok())
            .map(|snapshot| snapshot.daily_vigor_max)
            .unwrap_or_default();
    }
    if state.daily_vigor_day != day {
        state.daily_vigor_day = day;
        state.daily_vigor_used = 0;
    }
    let cap = ctx
        .gamedata
        .and_then(|g| g.dorm3d_setting("daily_vigor_max"))
        .ok_or(())?;
    let has_vigor = state
        .daily_vigor_used
        .checked_add(vigor)
        .filter(|v| *v <= cap)
        .is_some();
    if !has_vigor && mode == FavorMode::Trigger {
        return Err(());
    }
    if has_vigor {
        state.daily_vigor_used += vigor;
    }
    let amount = if has_vigor {
        number(trigger, "num")
            .ok_or(())?
            .checked_mul(count)
            .ok_or(())?
    } else {
        0
    };
    let delta = amount.min(max_favor.saturating_sub(favor));
    ship.favor_exp = ship.favor_exp.checked_add(delta).ok_or(())?;
    ship.daily_favor = ship.daily_favor.saturating_add(delta);
    if !repeated {
        ship.regular_trigger.push(trigger_id);
    }
    Ok(())
}

fn update_ins(ins: &mut BTreeMap<u32, ApartmentIns>, state: &Dorm3dState) {
    ins.extend(
        state
            .ins
            .values()
            .filter_map(|bytes| ApartmentIns::decode(bytes.as_slice()).ok())
            .map(|item| (item.ship_group, item)),
    );
}

pub fn room_unlock(ctx: &Ctx<'_>, commander: Commander, req: Cs28001) -> Option<Sc28002> {
    let baseline = ctx
        .snapshot
        .and_then(|snapshot| snapshot.frame(28000))
        .and_then(|frame| Sc28000::decode(frame.payload.as_slice()).ok())
        .unwrap_or_default();
    let result = ctx.player_state.and_then(|store| {
        store.write(Some(commander.0), |doc| {
            let mut state = doc.dorm3d.clone().unwrap_or_default();
            let mut ins: BTreeMap<_, _> = baseline
                .ins
                .iter()
                .cloned()
                .map(|item| (item.ship_group, item))
                .collect();
            if let Some(room) = decode(state.rooms.get(&req.room_id)).or_else(|| {
                baseline
                    .rooms
                    .iter()
                    .find(|room| room.id == req.room_id)
                    .cloned()
            }) {
                update_ins(&mut ins, &state);
                return Ok((room, ins.into_values().collect()));
            }
            let row = table(ctx, "rooms", req.room_id).ok_or(StoreError::Rejected(()))?;
            let costs = costs(row, "unlock_item").ok_or(StoreError::Rejected(()))?;
            let Some(base) = inventory(ctx, commander.0, doc) else {
                return Err(StoreError::Rejected(()));
            };
            let ledger = doc.inventory.clone().unwrap_or_default();
            let next = base
                .spend(&ledger, &costs)
                .map_err(|_| StoreError::Rejected(()))?;
            let room = ApartmentRoom {
                id: req.room_id,
                ..Default::default()
            };
            if number(row, "type") == Some(2)
                && let Some(groups) = row.get("character").and_then(list)
            {
                for group in groups
                    .into_iter()
                    .filter_map(Value::as_u64)
                    .filter_map(|v| u32::try_from(v).ok())
                {
                    if owned_ship(ctx, &state, group).is_none()
                        && let std::collections::btree_map::Entry::Vacant(entry) =
                            state.ships.entry(group)
                    {
                        let ship = ApartmentShip {
                            ship_group: group,
                            favor_lv: 1,
                            favor_exp: 0,
                            regular_trigger: vec![],
                            daily_favor: 0,
                            dialogues: vec![],
                            skins: vec![],
                            cur_skin: 0,
                            name: String::new(),
                            name_cd: 0,
                            visit_time: 0,
                            hidden_info: vec![],
                        };
                        entry.insert(ship.encode_to_vec());
                        state.ins.insert(
                            group,
                            ApartmentIns {
                                ship_group: group,
                                care_flag: 0,
                                cur_back: 0,
                                cur_comm_id: 0,
                                comm_list: vec![],
                                phone_list: vec![],
                                friend_list: vec![],
                            }
                            .encode_to_vec(),
                        );
                    }
                }
            }
            state.rooms.insert(req.room_id, room.encode_to_vec());
            if !crate::dorm3d::overview::valid_state(&state) {
                return Err(StoreError::Rejected(()));
            }
            update_ins(&mut ins, &state);
            doc.dorm3d = Some(state);
            doc.inventory = Some(next);
            Ok((room, ins.into_values().collect()))
        })
    });
    let (result, room, ins) = match result {
        Some(Ok((room, ins))) => (0, room, ins),
        _ => (1, ApartmentRoom::default(), Vec::new()),
    };
    Some(Sc28002 { result, room, ins })
}

fn advance_weekly_task(ctx: &Ctx<'_>, state: &mut Dorm3dState, now: u32) -> Option<TaskProgress> {
    let data = ctx.gamedata?;
    let task_id = data.dorm3d_setting("drom3d_weekly_task")?;
    let task = data
        .dorm3d("task_data_template", task_id)
        .or_else(|| data.tasks.get(&task_id))?;
    if number(task, "sub_type") != Some(500) {
        return None;
    }
    let target = number(task, "target_num")?;
    let info = ctx
        .snapshot
        .and_then(|snapshot| snapshot.frame(20001))
        .and_then(|frame| Sc20001::decode(frame.payload.as_slice()).ok())?
        .info
        .into_iter()
        .find(|info| info.id == task_id && info.submit_time == 0)?;
    let now = now.saturating_add(8 * 60 * 60);
    let day = now / 86_400;
    let week = now.saturating_add(3 * 86_400) / 604_800;
    let mut progress = state
        .weekly_task
        .as_ref()
        .filter(|stored| stored.id == task_id && stored.week == week)
        .map(|stored| stored.progress)
        .unwrap_or(info.progress);
    let last_day = state
        .weekly_task
        .as_ref()
        .filter(|stored| stored.id == task_id && stored.week == week)
        .map(|stored| stored.last_day)
        .unwrap_or(0);
    if progress >= target || day == last_day {
        return None;
    }
    progress = progress.saturating_add(1).min(target);
    state.weekly_task = Some(crate::player::document::Dorm3dWeeklyTask {
        id: task_id,
        progress,
        last_day: day,
        week,
    });
    Some(TaskProgress {
        id: task_id,
        progress,
    })
}

pub fn trigger_favor(ctx: &Ctx<'_>, commander: Commander, req: Cs28003) -> Option<Reply<Sc28004>> {
    table(ctx, "favor_trigger", req.trigger_id)?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc.dorm3d.clone().unwrap_or_default();
        let mut ship = owned_ship(ctx, &state, req.ship_group).ok_or(())?;
        apply_favor(
            ctx,
            &mut state,
            &mut ship,
            req.trigger_id,
            1,
            ctx.clock.unix_seconds(),
            FavorMode::Trigger,
        )?;
        state.ships.insert(req.ship_group, ship.encode_to_vec());
        let task_progress = advance_weekly_task(ctx, &mut state, ctx.clock.unix_seconds());
        doc.dorm3d = Some(state);
        Ok::<_, ()>(task_progress)
    })?;
    let mut reply = Reply::from(Sc28004 {
        result: if result.is_ok() { 0 } else { 1 },
    });
    if let Ok(Some(progress)) = result {
        reply.pushes.push(crate::network::router::Push {
            packet_id: 20002,
            payload: Sc20002 {
                info: vec![progress],
            }
            .encode_to_vec(),
        });
    }
    Some(reply)
}

pub fn level_up(ctx: &Ctx<'_>, commander: Commander, req: Cs28005) -> Option<Sc28006> {
    let mut drop_list = Vec::new();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc.dorm3d.clone().unwrap_or_default();
        let mut ship = owned_ship(ctx, &state, req.ship_group).ok_or(StoreError::Rejected(()))?;
        let row_id = ctx
            .gamedata
            .and_then(|g| g.dorm3d_rows("favor"))
            .and_then(|rows| {
                rows.iter()
                    .find(|(_, r)| {
                        number(r, "char_id") == Some(req.ship_group)
                            && number(r, "level") == Some(ship.favor_lv.saturating_add(1))
                    })
                    .map(|(id, _)| *id)
            })
            .ok_or(StoreError::Rejected(()))?;
        let row = table(ctx, "favor", row_id).ok_or(StoreError::Rejected(()))?;
        let threshold = number(row, "favor_exp").ok_or(StoreError::Rejected(()))?;
        if ship.favor_exp < threshold {
            return Err(StoreError::Rejected(()));
        }
        let mut drops = Vec::new();
        for value in row
            .get("levelup_item")
            .and_then(list)
            .ok_or(StoreError::Rejected(()))?
        {
            let entry = list(value).ok_or(StoreError::Rejected(()))?;
            let kind = u32::try_from(
                entry
                    .first()
                    .copied()
                    .and_then(Value::as_u64)
                    .ok_or(StoreError::Rejected(()))?,
            )
            .map_err(|_| StoreError::Rejected(()))?;
            let id = u32::try_from(
                entry
                    .get(1)
                    .copied()
                    .and_then(Value::as_u64)
                    .ok_or(StoreError::Rejected(()))?,
            )
            .map_err(|_| StoreError::Rejected(()))?;
            let count = u32::try_from(
                entry
                    .get(2)
                    .copied()
                    .and_then(Value::as_u64)
                    .ok_or(StoreError::Rejected(()))?,
            )
            .map_err(|_| StoreError::Rejected(()))?;
            if id == 0 || count == 0 {
                return Err(StoreError::Rejected(()));
            }
            match kind {
                26 => {
                    let room_id = table(ctx, "furniture_template", id)
                        .and_then(|row| number(row, "room_id"))
                        .ok_or(StoreError::Rejected(()))?;
                    let mut room =
                        owned_room(ctx, &state, room_id).ok_or(StoreError::Rejected(()))?;
                    for _ in 0..count {
                        room.furnitures
                            .push(shokaku_core::proto::ApartmentFurniture {
                                furniture_id: id,
                                slot_id: 0,
                            });
                    }
                    state.rooms.insert(room_id, room.encode_to_vec());
                }
                27 => {
                    let current = state
                        .gifts
                        .get(&id)
                        .copied()
                        .or_else(|| {
                            ctx.snapshot
                                .and_then(|s| s.frame(28000))
                                .and_then(|f| Sc28000::decode(f.payload.as_slice()).ok())
                                .and_then(|s| {
                                    s.gifts
                                        .into_iter()
                                        .find(|x| x.gift_id == id)
                                        .map(|x| [x.number, x.used_number])
                                })
                        })
                        .unwrap_or([0, 0]);
                    state
                        .gifts
                        .insert(id, [current[0].saturating_add(count), current[1]]);
                }
                29 => {
                    state.livingarea_covers.insert(id);
                }
                1 | 2 => {
                    drops.push(crate::inventory::ledger::Drop {
                        kind: DropKind::from_lua(kind),
                        id,
                        count: u64::from(count),
                    });
                }
                _ => return Err(StoreError::Rejected(())),
            }
            drop_list.push(Dropinfo {
                r#type: kind,
                id,
                number: count,
            });
        }
        if !drops.is_empty() {
            let base = inventory(ctx, commander.0, doc).ok_or(StoreError::Rejected(()))?;
            let ledger = doc.inventory.clone().unwrap_or_default();
            doc.inventory = Some(
                base.grant(&ledger, &drops)
                    .map_err(|_| StoreError::Rejected(()))?,
            );
        }
        ship.favor_exp -= threshold;
        ship.favor_lv += 1;
        state.ships.insert(req.ship_group, ship.encode_to_vec());
        doc.dorm3d = Some(state);
        Ok(())
    })?;
    Some(Sc28006 {
        result: if result.is_ok() { 0 } else { 1 },
        drop_list: if result.is_ok() { drop_list } else { vec![] },
    })
}

pub fn replace_furniture(ctx: &Ctx<'_>, commander: Commander, req: Cs28007) -> Option<Sc28008> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc.dorm3d.clone().unwrap_or_default();
        let mut room = owned_room(ctx, &state, req.room_id).ok_or(StoreError::Rejected(()))?;
        for item in &req.furnitures {
            let slot = table(ctx, "furniture_slot_template", item.slot_id)
                .ok_or(StoreError::Rejected(()))?;
            if number(slot, "room_id") != Some(req.room_id) {
                return Err(StoreError::Rejected(()));
            }
            if let Some(piece) = room
                .furnitures
                .iter_mut()
                .find(|piece| piece.slot_id == item.slot_id)
            {
                piece.slot_id = 0;
            }
            if item.furniture_id == 0 {
                continue;
            }
            let furniture = table(ctx, "furniture_template", item.furniture_id)
                .ok_or(StoreError::Rejected(()))?;
            let targets = furniture
                .get("target_slots")
                .and_then(list)
                .unwrap_or_default();
            if !targets
                .iter()
                .any(|value| value.as_u64() == Some(u64::from(item.slot_id)))
            {
                return Err(StoreError::Rejected(()));
            }
            if let Some(piece) = room
                .furnitures
                .iter_mut()
                .find(|piece| piece.furniture_id == item.furniture_id && piece.slot_id == 0)
            {
                piece.slot_id = item.slot_id;
            } else {
                let count = room
                    .furnitures
                    .iter()
                    .filter(|piece| piece.furniture_id == item.furniture_id)
                    .count();
                if count
                    >= state
                        .furniture
                        .get(&item.furniture_id)
                        .copied()
                        .unwrap_or(0) as usize
                {
                    return Err(StoreError::Rejected(()));
                }
                room.furnitures.push(item.clone());
            }
        }
        state.rooms.insert(req.room_id, room.encode_to_vec());
        doc.dorm3d = Some(state);
        Ok(())
    })?;
    Some(Sc28008 {
        result: if result.is_ok() { 0 } else { 1 },
    })
}

pub fn give_gift(ctx: &Ctx<'_>, commander: Commander, req: Cs28009) -> Option<Sc28010> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc.dorm3d.clone().unwrap_or_default();
        let mut ship = owned_ship(ctx, &state, req.ship_group).ok_or(StoreError::Rejected(()))?;
        if req.gifts.is_empty() || req.gifts.len() > 32 {
            return Err(StoreError::Rejected(()));
        }
        let mut ids = BTreeSet::new();
        for gift in &req.gifts {
            if gift.number == 0 || !ids.insert(gift.gift_id) {
                return Err(StoreError::Rejected(()));
            }
            let row = table(ctx, "gift", gift.gift_id).ok_or(StoreError::Rejected(()))?;
            if number(row, "ship_group_id").is_some_and(|v| v != 0 && v != req.ship_group) {
                return Err(StoreError::Rejected(()));
            }
            let available = state
                .gifts
                .get(&gift.gift_id)
                .copied()
                .or_else(|| {
                    ctx.snapshot
                        .and_then(|s| s.frame(28000))
                        .and_then(|f| Sc28000::decode(f.payload.as_slice()).ok())
                        .and_then(|s| {
                            s.gifts
                                .into_iter()
                                .find(|g| g.gift_id == gift.gift_id)
                                .map(|g| [g.number, g.used_number])
                        })
                })
                .unwrap_or([0, 0]);
            if available[0] < gift.number {
                return Err(StoreError::Rejected(()));
            }
            state.gifts.insert(
                gift.gift_id,
                [
                    available[0] - gift.number,
                    available[1].saturating_add(gift.number),
                ],
            );
            let trigger_id = number(row, "favor_trigger_id").ok_or(StoreError::Rejected(()))?;
            apply_favor(
                ctx,
                &mut state,
                &mut ship,
                trigger_id,
                gift.number,
                ctx.clock.unix_seconds(),
                FavorMode::Gift,
            )
            .map_err(|_| StoreError::Rejected(()))?;
        }
        state.ships.insert(req.ship_group, ship.encode_to_vec());
        doc.dorm3d = Some(state);
        Ok(())
    })?;
    Some(Sc28010 {
        result: if result.is_ok() { 0 } else { 1 },
    })
}
