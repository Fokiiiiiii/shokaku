use crate::{
    inventory::ledger::{Cost, DropKind, Inventory},
    network::router::{Commander, Ctx},
    packet::Packet,
    player::document::Dorm3dState,
    proto::*,
};
use prost::Message;
use serde_json::Value;
use shokaku_core::proto::{ApartmentIns, ApartmentRoom, ApartmentShip};
use std::collections::BTreeSet;

const CALL_NAME_MAX_CHARS: usize = 14;
const CALL_NAME_COOLDOWN_SECONDS: u32 = 172_800;
const MAX_HIDDEN_PARTS: usize = 64;

pub struct Invite;
impl Packet for Invite {
    const REQUEST: u16 = 28019;
    const RESPONSE: u16 = 28020;
    type Request = Cs28019;
    type Response = Sc28020;
}

pub struct SetCall;
impl Packet for SetCall {
    const REQUEST: u16 = 28021;
    const RESPONSE: u16 = 28022;
    type Request = Cs28021;
    type Response = Sc28022;
}

pub struct Discuss;
impl Packet for Discuss {
    const REQUEST: u16 = 28028;
    const RESPONSE: u16 = 28029;
    type Request = Cs28028;
    type Response = Sc28029;
}

pub struct HiddenParts;
impl Packet for HiddenParts {
    const REQUEST: u16 = 28038;
    const RESPONSE: u16 = 28039;
    type Request = Cs28038;
    type Response = Sc28039;
}

fn snapshot(ctx: &Ctx<'_>) -> Option<Sc28000> {
    Sc28000::decode(ctx.snapshot?.frame(28000)?.payload.as_slice()).ok()
}

fn owned_ship(ctx: &Ctx<'_>, state: &Dorm3dState, group: u32) -> Option<ApartmentShip> {
    state
        .ships
        .get(&group)
        .and_then(|bytes| ApartmentShip::decode(bytes.as_slice()).ok())
        .or_else(|| {
            snapshot(ctx)?
                .ships
                .into_iter()
                .find(|ship| ship.ship_group == group)
        })
}

fn owned_room(ctx: &Ctx<'_>, state: &Dorm3dState, id: u32) -> Option<ApartmentRoom> {
    state
        .rooms
        .get(&id)
        .and_then(|bytes| ApartmentRoom::decode(bytes.as_slice()).ok())
        .or_else(|| snapshot(ctx)?.rooms.into_iter().find(|room| room.id == id))
}

fn invited_room(
    room: Option<ApartmentRoom>,
    room_id: u32,
    group: u32,
) -> Result<ApartmentRoom, ()> {
    let mut room = room.unwrap_or(ApartmentRoom {
        id: room_id,
        ..Default::default()
    });
    if room.ships.contains(&group) {
        return Err(());
    }
    room.ships.push(group);
    Ok(room)
}

fn array_ids(value: Option<&Value>) -> Vec<u32> {
    fn append(value: &Value, result: &mut Vec<u32>) {
        match value {
            Value::Number(number) => {
                if let Some(id) = number.as_u64().and_then(|v| u32::try_from(v).ok()) {
                    result.push(id);
                }
            }
            Value::Array(values) => values.iter().for_each(|value| append(value, result)),
            _ => {}
        }
    }
    let mut result = Vec::new();
    if let Some(value) = value {
        append(value, &mut result);
    }
    result
}

fn invite_cost(ctx: &Ctx<'_>, row: &Value, group: u32) -> Result<Option<Cost>, ()> {
    let Some(values) = row.get("invite_cost").and_then(Value::as_array) else {
        return Ok(None);
    };
    let goods_id = values.iter().find_map(|entry| {
        let pair = entry.as_array()?;
        (pair.first()?.as_u64()? == u64::from(group))
            .then(|| u32::try_from(pair.get(1)?.as_u64()?).ok())?
    });
    let Some(goods_id) = goods_id else {
        return Ok(None);
    };
    let goods = ctx
        .gamedata
        .ok_or(())?
        .shop_templates()
        .find_map(|(id, row)| (*id == goods_id).then_some(row))
        .ok_or(())?;
    let resource = goods
        .get("resource_type")
        .and_then(Value::as_u64)
        .and_then(|value| u32::try_from(value).ok())
        .ok_or(())?;
    let base = goods
        .get("resource_num")
        .and_then(Value::as_u64)
        .ok_or(())?;
    let discount = goods
        .get("discount")
        .and_then(Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
        .unwrap_or(0);
    let price = if discount > 0 && discount <= 100 {
        base.checked_mul(u64::from(100 - discount)).ok_or(())? / 100
    } else {
        base
    };
    Ok(Some(Cost {
        kind: DropKind::from_lua(1),
        id: resource,
        count: price,
    }))
}

fn base_inventory(ctx: &Ctx<'_>) -> Option<Inventory> {
    Inventory::from_login(
        &ctx.snapshot?.frame(11003)?.payload,
        &ctx.snapshot?.frame(15001)?.payload,
    )
}

pub fn invite(ctx: &Ctx<'_>, commander: Commander, req: Cs28019) -> Option<Sc28020> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let data = ctx.gamedata.ok_or(())?;
        let config = data.dorm3d("rooms", req.room_id).ok_or(())?;
        let invited = array_ids(config.get("character_pay"));
        let mut state = doc.dorm3d.clone().unwrap_or_default();
        if !invited.contains(&req.ship_group) || owned_ship(ctx, &state, req.ship_group).is_none() {
            return Err(());
        }
        let room = invited_room(
            owned_room(ctx, &state, req.room_id),
            req.room_id,
            req.ship_group,
        )?;
        if let Some(cost) = invite_cost(ctx, config, req.ship_group)?
            && cost.count > 0
        {
            let base = base_inventory(ctx).ok_or(())?;
            let next = base
                .spend(&doc.inventory.clone().unwrap_or_default(), &[cost])
                .map_err(|_| ())?;
            doc.inventory = Some(next);
        }
        state.rooms.insert(req.room_id, room.encode_to_vec());
        if !crate::dorm3d::overview::valid_state(&state) {
            return Err(());
        }
        doc.dorm3d = Some(state);
        Ok::<_, ()>(())
    })?;
    Some(Sc28020 {
        result: u32::from(result.is_err()),
    })
}

pub fn set_call(ctx: &Ctx<'_>, commander: Commander, req: Cs28021) -> Option<Sc28022> {
    let now = ctx.clock.unix_seconds();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc.dorm3d.clone().unwrap_or_default();
        let mut ship = owned_ship(ctx, &state, req.ship_group).ok_or(())?;
        apply_call_name(&mut ship, req.name, now)?;
        state.ships.insert(ship.ship_group, ship.encode_to_vec());
        if !crate::dorm3d::overview::valid_state(&state) {
            return Err(());
        }
        doc.dorm3d = Some(state);
        Ok::<_, ()>(())
    })?;
    Some(Sc28022 {
        result: u32::from(result.is_err()),
    })
}

fn apply_call_name(ship: &mut ApartmentShip, name: String, now: u32) -> Result<(), ()> {
    if name.chars().count() > CALL_NAME_MAX_CHARS
        || name.chars().any(char::is_whitespace)
        || ship.name_cd > now
    {
        return Err(());
    }
    ship.name = name;
    ship.name_cd = now.saturating_add(CALL_NAME_COOLDOWN_SECONDS);
    Ok(())
}

fn chat_replies(ctx: &Ctx<'_>, id: u32) -> Option<Vec<u32>> {
    let word = ctx.gamedata?.dorm3d("ins_chat_language", id)?;
    let mut result = Vec::new();
    let Some(options) = word.get("option").and_then(Value::as_array) else {
        return Some(result);
    };
    for item in options {
        let pair = item.as_array()?;
        result.push(u32::try_from(pair.first()?.as_u64()?).ok()?);
    }
    Some(result)
}

fn apply_discuss(ctx: &Ctx<'_>, ins: &mut ApartmentIns, req: &Cs28028, now: u32) -> Result<(), ()> {
    match req.r#type {
        1 => {
            if !ins.comm_list.iter().any(|item| item.id == req.id) {
                return Err(());
            }
            let topic = ctx
                .gamedata
                .and_then(|g| g.dorm3d("ins_chat_group", req.id))
                .ok_or(())?;
            if !array_ids(topic.get("content")).contains(&req.chat_id) {
                return Err(());
            }
            let replies = chat_replies(ctx, req.chat_id).ok_or(())?;
            if !replies.is_empty() && !replies.contains(&req.value) {
                return Err(());
            }
            let item = ins
                .comm_list
                .iter_mut()
                .find(|item| item.id == req.id)
                .ok_or(())?;
            if item.reply_list.iter().any(|reply| reply.key == req.chat_id) {
                return Err(());
            }
            item.reply_list.push(Keyvalue {
                key: req.chat_id,
                value: req.value,
            });
            item.read_flag = 0;
        }
        2 => {
            let post = ins
                .friend_list
                .iter_mut()
                .find(|item| item.id == req.id)
                .ok_or(())?;
            let config = ctx
                .gamedata
                .and_then(|g| g.dorm3d("ins_template", req.id))
                .ok_or(())?;
            let discuss = array_ids(config.get("discuss"));
            if !discuss.contains(&req.chat_id) {
                return Err(());
            }
            let comment = ctx
                .gamedata
                .and_then(|g| g.dorm3d("ins_player_template", req.chat_id))
                .ok_or(())?;
            let messages = comment.get("message").and_then(Value::as_array).ok_or(())?;
            let index = usize::try_from(req.value).map_err(|_| ())?;
            if index == 0 || index > messages.len() {
                return Err(());
            }
            if post.reply_list.iter().any(|reply| reply.key == req.chat_id) {
                return Err(());
            }
            post.reply_list.push(ReplyFriend {
                key: req.chat_id,
                value: req.value,
                time: now,
            });
        }
        _ => return Err(()),
    }
    Ok(())
}

pub fn discuss(ctx: &Ctx<'_>, commander: Commander, req: Cs28028) -> Option<Sc28029> {
    let now = ctx.clock.unix_seconds();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc.dorm3d.clone().unwrap_or_default();
        let mut ins = state
            .ins
            .get(&req.ship_id)
            .and_then(|bytes| ApartmentIns::decode(bytes.as_slice()).ok())
            .or_else(|| {
                snapshot(ctx)?
                    .ins
                    .into_iter()
                    .find(|v| v.ship_group == req.ship_id)
            })
            .ok_or(())?;
        if ins.ship_group != req.ship_id {
            return Err(());
        }
        apply_discuss(ctx, &mut ins, &req, now)?;
        state.ins.insert(req.ship_id, ins.encode_to_vec());
        if !crate::dorm3d::overview::valid_state(&state) {
            return Err(());
        }
        doc.dorm3d = Some(state);
        Ok::<_, ()>(())
    })?;
    Some(Sc28029 {
        result: u32::from(result.is_err()),
        drop_list: Vec::new(),
    })
}

pub fn hidden_parts(ctx: &Ctx<'_>, commander: Commander, req: Cs28038) -> Option<Sc28039> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let data = ctx.gamedata.ok_or(())?;
        let mut state = doc.dorm3d.clone().unwrap_or_default();
        let mut ship = owned_ship(ctx, &state, req.ship_group).ok_or(())?;
        let config = data.dorm3d("dorm_template", req.ship_group).ok_or(())?;
        let default_skin = config
            .get("skin_model")
            .and_then(Value::as_u64)
            .and_then(|value| u32::try_from(value).ok())
            .ok_or(())?;
        apply_hidden_parts(&mut ship, default_skin, req.skin_id, req.hidden_parts)?;
        state.ships.insert(req.ship_group, ship.encode_to_vec());
        if !crate::dorm3d::overview::valid_state(&state) {
            return Err(());
        }
        doc.dorm3d = Some(state);
        Ok::<_, ()>(())
    })?;
    Some(Sc28039 {
        result: u32::from(result.is_err()),
    })
}

fn apply_hidden_parts(
    ship: &mut ApartmentShip,
    default_skin: u32,
    skin_id: u32,
    parts: Vec<u32>,
) -> Result<(), ()> {
    if skin_id == 0
        || (skin_id != default_skin && !ship.skins.contains(&skin_id))
        || parts.len() > MAX_HIDDEN_PARTS
    {
        return Err(());
    }
    let unique: BTreeSet<_> = parts.iter().copied().collect();
    if unique.len() != parts.len() || unique.contains(&0) {
        return Err(());
    }
    if let Some(info) = ship
        .hidden_info
        .iter_mut()
        .find(|item| item.skin_id == skin_id)
    {
        info.hidden_parts = parts;
    } else {
        ship.hidden_info.push(SkinHiddenInfo {
            skin_id,
            hidden_parts: parts,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn call_name_limits_and_reply_validation_constants_match_client_contract() {
        assert_eq!(CALL_NAME_MAX_CHARS, 14);
        assert_eq!(CALL_NAME_COOLDOWN_SECONDS, 48 * 60 * 60);
        assert_eq!(MAX_HIDDEN_PARTS, 64);
    }

    #[test]
    fn nested_config_ids_are_flattened_for_room_and_chat_links() {
        let value = serde_json::json!([[101, 202], [303]]);
        assert_eq!(array_ids(Some(&value)), vec![101, 202, 303]);
    }

    #[test]
    fn invitation_can_be_recorded_before_the_personal_room_is_unlocked() {
        let room = invited_room(None, 4, 20220).unwrap();
        assert_eq!(room.id, 4);
        assert_eq!(room.ships, [20220]);
        assert!(invited_room(Some(room), 4, 20220).is_err());
    }

    #[test]
    fn call_name_change_records_the_lua_cooldown_and_rejects_early_changes() {
        let mut ship = ApartmentShip::default();
        assert_eq!(
            apply_call_name(&mut ship, "ご主人様".to_owned(), 100),
            Ok(())
        );
        assert_eq!(ship.name_cd, 100 + CALL_NAME_COOLDOWN_SECONDS);
        assert!(apply_call_name(&mut ship, "別の名前".to_owned(), 101).is_err());
    }

    #[test]
    fn hidden_parts_replace_the_skin_record_and_require_an_owned_skin() {
        let mut ship = ApartmentShip {
            ship_group: 20220,
            skins: vec![202202],
            ..Default::default()
        };
        apply_hidden_parts(&mut ship, 202201, 202202, vec![1, 2]).unwrap();
        apply_hidden_parts(&mut ship, 202201, 202202, vec![3]).unwrap();
        assert_eq!(ship.hidden_info.len(), 1);
        assert_eq!(ship.hidden_info[0].hidden_parts, vec![3]);
        assert!(apply_hidden_parts(&mut ship, 202201, 999999, vec![]).is_err());
    }
}
