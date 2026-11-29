use crate::{
    inventory::ledger::{Cost, Drop, DropKind, Inventory},
    login::roster::Roster,
    network::router::{Commander, Ctx, Reply},
    player::document::{PlayerDocument, SkillAcademyState, SkillLesson},
    proto::*,
};
use prost::Message;
use serde_json::Value;
use std::collections::BTreeSet;

const CLASS_FIELD_RESOURCE: u32 = 10;
const CLASS_PACK_ID: u32 = 16_501;
const CLASS_PACK_EXP: u32 = 1;
const CLASS_PACK_LIMIT: u32 = 3_000;
const SKILL_EXP_TO_NEXT: [u32; 9] = [100, 200, 400, 800, 1_400, 2_200, 3_200, 4_400, 5_800];

pub(crate) fn server_day(now: u32, region: crate::login::Region) -> u32 {
    now.saturating_sub(crate::login::monday_reference(region)) / 86_400
}

pub struct HarvestClassResource;
impl crate::packet::Packet for HarvestClassResource {
    const REQUEST: u16 = 22_009;
    const RESPONSE: u16 = 22_010;
    type Request = Cs22009;
    type Response = Sc22010;
}

pub struct UseShipExpBooks;
impl crate::packet::Packet for UseShipExpBooks {
    const REQUEST: u16 = 22_011;
    const RESPONSE: u16 = 22_012;
    type Request = Cs22011;
    type Response = Sc22012;
}

pub struct QuickFinishLesson;
impl crate::packet::Packet for QuickFinishLesson {
    const REQUEST: u16 = 22_014;
    const RESPONSE: u16 = 22_015;
    type Request = Cs22014;
    type Response = Sc22015;
}

pub struct StartLesson;
impl crate::packet::Packet for StartLesson {
    const REQUEST: u16 = 22_201;
    const RESPONSE: u16 = 22_202;
    type Request = Cs22201;
    type Response = Sc22202;
}

fn inventory(ctx: &Ctx<'_>) -> Option<Inventory> {
    Inventory::from_login(ctx.snapshot?.payload(11003)?, ctx.snapshot?.payload(15001)?)
}

fn number(value: &Value) -> Option<u32> {
    value
        .as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .or_else(|| value.as_str()?.parse().ok())
}

fn item_exp(ctx: &Ctx<'_>, id: u32) -> Option<u32> {
    let value = ctx.gamedata?.item(id)?.usage_arg.as_ref()?;
    if let Some(value) = number(value) {
        return Some(value);
    }
    value.as_array()?.first().and_then(number)
}

fn ship_exp_book_ids(ctx: &Ctx<'_>) -> Option<BTreeSet<u32>> {
    let description = ctx
        .gamedata?
        .gameset("ship_exp_books")?
        .description
        .as_ref()?;
    Some(description.as_array()?.iter().filter_map(number).collect())
}

pub fn harvest_class_resource(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: Cs22009,
) -> Option<Sc22010> {
    let state = ctx.player_state?;
    let inv = inventory(ctx)?;
    let (result, exp_in_well) = if request.r#type != 0 {
        (1, 0)
    } else {
        let write = state.write(Some(commander.0), |document| {
            let ledger = document.inventory.clone().unwrap_or_default();
            let effective = inv.effective(&ledger);
            let exp_in_well = effective.balance(DropKind::Resource, CLASS_FIELD_RESOURCE);
            let owned = effective.balance(DropKind::Item, CLASS_PACK_ID);
            let count = (exp_in_well / u64::from(CLASS_PACK_EXP))
                .min(u64::from(CLASS_PACK_LIMIT).saturating_sub(owned));
            if count == 0 {
                return Err(());
            }
            let count = u32::try_from(count).map_err(|_| ())?;
            let next = inv
                .spend(
                    &ledger,
                    &[Cost {
                        kind: DropKind::Resource,
                        id: CLASS_FIELD_RESOURCE,
                        count: u64::from(count) * u64::from(CLASS_PACK_EXP),
                    }],
                )
                .and_then(|ledger| {
                    inv.grant(
                        &ledger,
                        &[Drop {
                            kind: DropKind::Item,
                            id: CLASS_PACK_ID,
                            count: u64::from(count),
                        }],
                    )
                })
                .map_err(|_| ())?;
            document.inventory = Some(next);
            u32::try_from(exp_in_well - u64::from(count) * u64::from(CLASS_PACK_EXP))
                .map_err(|_| ())
        })?;
        match write {
            Ok(exp_in_well) => (0, exp_in_well),
            Err(_) => (1, 0),
        }
    };
    Some(Sc22010 {
        result,
        exp_in_well,
    })
}

pub(crate) fn ship_bytes(
    document: &PlayerDocument,
    ctx: &Ctx<'_>,
    ship_id: u32,
) -> Option<Vec<u8>> {
    if let Some(bytes) = document.meta_ship_updates.get(&ship_id) {
        return Some(bytes.clone());
    }
    let roster = Roster::new(ctx.snapshot?, ctx.grant, document);
    let bytes = roster.ship_bytes(ship_id)?;
    let bytes = crate::login::snapshot::normalize_snapshot_ship(&bytes)?;
    match ctx.gamedata {
        Some(data) => project_missing_skills(&bytes, data),
        None => Some(bytes),
    }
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

fn add_ship_exp(ship: &mut Shipinfo, amount: u32, ctx: &Ctx<'_>) -> Option<()> {
    let data = ctx.gamedata?;
    let mut total = ship.exp.saturating_add(amount);
    while ship.level < ship.max_level {
        let need = data.ship_level_exp(ship.level)?;
        if need == 0 || total < need {
            break;
        }
        total -= need;
        ship.level += 1;
    }
    if ship.level >= ship.max_level {
        total = 0;
    }
    ship.exp = total;
    Some(())
}

pub fn use_ship_exp_books(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: Cs22011,
) -> Option<Sc22012> {
    let state = ctx.player_state?;
    let inv = inventory(ctx)?;
    let accepted = ship_exp_book_ids(ctx)?;
    let result = state.write(Some(commander.0), |document| {
        let operation = (|| -> Option<()> {
            let mut ship =
                Shipinfo::decode(ship_bytes(document, ctx, request.ship_id)?.as_slice()).ok()?;
            if ship.level >= ship.max_level || request.books.is_empty() {
                return None;
            }
            let mut unique = BTreeSet::new();
            let mut total_exp = 0u32;
            let mut costs = Vec::new();
            for book in &request.books {
                if !accepted.contains(&book.id) || book.num == 0 || !unique.insert(book.id) {
                    return None;
                }
                let exp = item_exp(ctx, book.id)?;
                total_exp = total_exp.checked_add(exp.checked_mul(book.num)?)?;
                costs.push(Cost {
                    kind: DropKind::Item,
                    id: book.id,
                    count: u64::from(book.num),
                });
            }
            if total_exp == 0 {
                return None;
            }
            add_ship_exp(&mut ship, total_exp, ctx)?;
            let ledger = inv
                .spend(&document.inventory.clone().unwrap_or_default(), &costs)
                .ok()?;
            document.inventory = Some(ledger);
            document
                .meta_ship_updates
                .insert(request.ship_id, ship.encode_to_vec());
            Some(())
        })();
        operation.ok_or(())
    })?;
    Some(Sc22012 {
        result: if result.is_ok() { 0 } else { 1 },
    })
}

fn skill_max(ctx: &Ctx<'_>, skill_id: u32) -> Option<u32> {
    Some(ctx.gamedata?.skill(skill_id)?.max_level.min(10))
}

pub(crate) fn add_skill_exp(
    ship: &mut Shipinfo,
    skill_id: u32,
    exp: u32,
    ctx: &Ctx<'_>,
) -> Option<()> {
    let max = skill_max(ctx, skill_id)?;
    let skill = ship
        .skill_id_list
        .iter_mut()
        .find(|skill| skill.skill_id == skill_id)?;
    if skill.skill_lv >= max {
        return Some(());
    }
    let mut level = skill.skill_lv;
    let mut total = skill.skill_exp.checked_add(exp)?;
    while level < max {
        let needed = ctx
            .gamedata?
            .world_config("skill_need_exp", level)
            .and_then(|row| row.get("exp"))
            .and_then(Value::as_u64)
            .and_then(|value| u32::try_from(value).ok())
            .or_else(|| {
                SKILL_EXP_TO_NEXT
                    .get(level.checked_sub(1)? as usize)
                    .copied()
            })?;
        if total < needed {
            break;
        }
        total -= needed;
        level += 1;
    }
    if level >= max {
        total = 0;
    }
    skill.skill_lv = level;
    skill.skill_exp = total;
    Some(())
}

fn book_lesson(ctx: &Ctx<'_>, item_id: u32, skill_id: u32) -> Option<(u32, u32)> {
    let item = ctx.gamedata?.item(item_id)?;
    if item.r#type != Some(10) {
        return None;
    }
    let args = item.usage_arg.as_ref()?.as_array()?;
    if args.len() < 4 {
        return None;
    }
    let duration = number(args.first()?)?;
    let base_exp = number(args.get(1)?)?;
    let skill_type = number(args.get(2)?)?;
    let bonus = number(args.get(3)?)?;
    let actual = if ctx.gamedata?.skill(skill_id)?.skill_type == Some(skill_type) {
        base_exp.checked_mul(100 + bonus)? / 100
    } else {
        base_exp
    };
    Some((duration, actual))
}

pub fn start_lesson(ctx: &Ctx<'_>, commander: Commander, request: Cs22201) -> Option<Sc22202> {
    let state = ctx.player_state?;
    let snapshot = ctx.snapshot?;
    let rooms = Sc22001::decode(snapshot.payload(22001)?)
        .ok()?
        .skill_class_num;
    let inv = inventory(ctx)?;
    let result = state.write(Some(commander.0), |document| {
        let operation = (|| -> Option<SkillClass> {
            if request.room_id == 0 || request.room_id > rooms || request.ship_id == 0 {
                return None;
            }
            if document.skill_academy.as_ref().is_some_and(|academy| {
                academy.lessons.contains_key(&request.room_id)
                    || academy
                        .lessons
                        .values()
                        .any(|lesson| lesson.ship_id == request.ship_id)
            }) {
                return None;
            }
            let ship =
                Shipinfo::decode(ship_bytes(document, ctx, request.ship_id)?.as_slice()).ok()?;
            let skill = ship
                .skill_id_list
                .iter()
                .find(|skill| skill.skill_id == request.skill_pos)?;
            if skill.skill_lv >= skill_max(ctx, request.skill_pos)? {
                return None;
            }
            let (duration, exp) = book_lesson(ctx, request.item_id, request.skill_pos)?;
            let now = ctx.clock.unix_seconds();
            let finish_time = now.checked_add(duration)?;
            let ledger = inv
                .spend(
                    &document.inventory.clone().unwrap_or_default(),
                    &[Cost {
                        kind: DropKind::Item,
                        id: request.item_id,
                        count: 1,
                    }],
                )
                .ok()?;
            document.inventory = Some(ledger);
            let academy = document
                .skill_academy
                .get_or_insert_with(SkillAcademyState::default);
            academy.lessons.insert(
                request.room_id,
                SkillLesson {
                    ship_id: request.ship_id,
                    skill_id: request.skill_pos,
                    item_id: request.item_id,
                    start_time: now,
                    finish_time,
                    exp,
                },
            );
            Some(SkillClass {
                room_id: request.room_id,
                ship_id: request.ship_id,
                start_time: now,
                finish_time,
                skill_pos: request.skill_pos,
                exp,
            })
        })();
        operation.ok_or(())
    })?;
    let info = result.ok();
    Some(Sc22202 {
        result: u32::from(info.is_none()),
        class_info: info,
    })
}

fn apply_lesson(document: &mut PlayerDocument, ctx: &Ctx<'_>, room: u32) -> Option<()> {
    let lesson = document.skill_academy.as_mut()?.lessons.remove(&room)?;
    let mut ship = Shipinfo::decode(ship_bytes(document, ctx, lesson.ship_id)?.as_slice()).ok()?;
    add_skill_exp(&mut ship, lesson.skill_id, lesson.exp, ctx)?;
    document
        .meta_ship_updates
        .insert(lesson.ship_id, ship.encode_to_vec());
    Some(())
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

pub fn quick_finish_lesson(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: Cs22014,
) -> Option<Sc22015> {
    let state = ctx.player_state?;
    let now = ctx.clock.unix_seconds();
    let result = state.write(Some(commander.0), |document| {
        let day = server_day(
            now,
            crate::login::Region::parse(&document.region).ok_or(())?,
        );
        let operation = (|| -> Option<()> {
            let academy = document.skill_academy.as_mut()?;
            let used = if academy.quick_finish_day == day {
                academy.quick_finishes
            } else {
                0
            };
            if used >= quick_finish_limit(ctx, now)
                || !academy.lessons.contains_key(&request.roomid)
            {
                return None;
            }
            apply_lesson(document, ctx, request.roomid)?;
            let academy = document.skill_academy.as_mut()?;
            academy.quick_finish_day = day;
            academy.quick_finishes = used + 1;
            Some(())
        })();
        operation.ok_or(())
    })?;
    Some(Sc22015 {
        result: if result.is_ok() { 0 } else { 1 },
    })
}

pub fn reply_with_class_push(
    ctx: &Ctx<'_>,
    commander: Commander,
    response: Sc22010,
) -> Option<Reply<Sc22010>> {
    let state = ctx.player_state?;
    let proficiency = state.read(Some(commander.0), |_| {
        Sc22001::decode(
            ctx.snapshot
                .and_then(|snapshot| snapshot.payload(22001))
                .unwrap_or_default(),
        )
        .map(|packet| packet.class.proficiency)
        .unwrap_or(0)
    })?;
    let exp_in_well = response.exp_in_well;
    Some(Reply::from(response).with_push(
        22_013,
        &Sc22013 {
            proficiency,
            exp_in_well,
        },
    ))
}

pub fn skill_class_book_resource() -> (u32, u32) {
    (CLASS_PACK_ID, CLASS_PACK_EXP)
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

    #[test]
    fn academy_constants_match_the_lua_pack_and_skill_curve() {
        assert_eq!(skill_class_book_resource(), (16_501, 1));
        assert_eq!(
            SKILL_EXP_TO_NEXT,
            [100, 200, 400, 800, 1_400, 2_200, 3_200, 4_400, 5_800]
        );
    }
}
