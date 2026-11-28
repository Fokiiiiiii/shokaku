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
pub(crate) fn owned_room(ctx: &Ctx<'_>, state: &Dorm3dState, id: u32) -> Option<ApartmentRoom> {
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
    let region = super::weekly::region(ctx);
    state.daily_vigor_used = super::weekly::vigor_used(state, now, region);
    state.vigor_week = super::weekly::week(now, region);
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

pub fn room_unlock(ctx: &Ctx<'_>, commander: Commander, req: Cs28001) -> Option<Reply<Sc28002>> {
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
                return Ok((room, ins.into_values().collect(), vec![]));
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
            let mut groups_to_check = Vec::new();
            if number(row, "type") == Some(2)
                && let Some(groups) = row.get("character").and_then(list)
            {
                for group in groups
                    .into_iter()
                    .filter_map(Value::as_u64)
                    .filter_map(|v| u32::try_from(v).ok())
                {
                    groups_to_check.push(group);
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
            update_ins(&mut ins, &state);
            let unlocked = groups_to_check
                .into_iter()
                .flat_map(|group| super::events::unlock(ctx, &mut state, group, None))
                .collect();
            if !crate::dorm3d::overview::valid_state(&state) {
                return Err(StoreError::Rejected(()));
            }
            doc.dorm3d = Some(state);
            doc.inventory = Some(next);
            Ok((room, ins.into_values().collect(), unlocked))
        })
    });
    let (result, room, ins, unlocked) = match result {
        Some(Ok((room, ins, unlocked))) => (0, room, ins, unlocked),
        _ => (1, ApartmentRoom::default(), Vec::new(), Vec::new()),
    };
    Some(super::events::with_unlocks(
        Sc28002 { result, room, ins },
        unlocked,
    ))
}

pub(crate) fn gift_count(ctx: &Ctx<'_>, state: &Dorm3dState, id: u32) -> [u32; 2] {
    state
        .gifts
        .get(&id)
        .copied()
        .or_else(|| {
            Sc28000::decode(ctx.snapshot?.payload(28000)?)
                .ok()?
                .gifts
                .into_iter()
                .find(|gift| gift.gift_id == id)
                .map(|gift| [gift.number, gift.used_number])
        })
        .unwrap_or_default()
}

pub(crate) fn grant_gift(
    ctx: &Ctx<'_>,
    state: &mut Dorm3dState,
    id: u32,
    count: u32,
) -> Option<()> {
    let [available, used] = gift_count(ctx, state, id);
    state
        .gifts
        .insert(id, [available.checked_add(count)?, used]);
    Some(())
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
        let task_progress = super::weekly::advance(ctx, &mut state);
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

pub fn level_up(ctx: &Ctx<'_>, commander: Commander, req: Cs28005) -> Option<Reply<Sc28006>> {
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
        let mut icon_frames = BTreeSet::new();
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
                14 => {
                    icon_frames.insert(id);
                }
                27 => grant_gift(ctx, &mut state, id, count).ok_or(StoreError::Rejected(()))?,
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
        let unlocked = super::events::unlock(ctx, &mut state, req.ship_group, None);
        if !icon_frames.is_empty() {
            doc.attire
                .get_or_insert_with(Default::default)
                .earned_icon_frames
                .extend(icon_frames);
        }
        doc.dorm3d = Some(state);
        Ok(unlocked)
    })?;
    let (result, drop_list, unlocked) = match result {
        Ok(unlocked) => (0, drop_list, unlocked),
        Err(_) => (1, vec![], vec![]),
    };
    Some(super::events::with_unlocks(
        Sc28006 { result, drop_list },
        unlocked,
    ))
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

pub fn give_gift(ctx: &Ctx<'_>, commander: Commander, req: Cs28009) -> Option<Reply<Sc28010>> {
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
            let available = gift_count(ctx, &state, gift.gift_id);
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
            let total = state.gifts_given.entry(req.ship_group).or_default();
            *total = total.saturating_add(gift.number);
        }
        state.ships.insert(req.ship_group, ship.encode_to_vec());
        let unlocked = super::events::unlock(ctx, &mut state, req.ship_group, None);
        doc.dorm3d = Some(state);
        Ok(unlocked)
    })?;
    let (result, unlocked) = match result {
        Ok(unlocked) => (0, unlocked),
        Err(_) => (1, vec![]),
    };
    Some(super::events::with_unlocks(Sc28010 { result }, unlocked))
}
