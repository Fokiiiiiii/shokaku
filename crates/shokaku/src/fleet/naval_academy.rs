use crate::inventory::ledger::{Cost, Drop, DropKind, Inventory};
use crate::network::router::{Commander, Ctx, Reply, Router};
use crate::packet::Packet;
use crate::player::store::StoreError;
use crate::proto::*;
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

const CLASS_FIELD_RESOURCE: u32 = 10;
const CLASS_EXP_PACK: u32 = 16_501;
const CLASS_EXP_PER_PACK: u32 = 3_000;
const CLASS_EXP_PACK_CAP: u64 = 3_000;
const MAX_DAILY_QUICK_FINISHES: u32 = 1;
#[cfg(test)]
const SKILL_LEVEL_EXP: [u32; 9] = [100, 200, 400, 800, 1_400, 2_200, 3_200, 4_400, 5_800];
const MAX_ACADEMY_SHIPS: usize = 20_000;
const MAX_ACADEMY_ROOMS: usize = 16;

pub struct HarvestClassResource;
impl Packet for HarvestClassResource {
    const REQUEST: u16 = 22_009;
    const RESPONSE: u16 = 22_010;
    type Request = Cs22009;
    type Response = Sc22010;
}

pub struct UseShipExpBooks;
impl Packet for UseShipExpBooks {
    const REQUEST: u16 = 22_011;
    const RESPONSE: u16 = 22_012;
    type Request = Cs22011;
    type Response = Sc22012;
}

pub struct QuickFinishLesson;
impl Packet for QuickFinishLesson {
    const REQUEST: u16 = 22_014;
    const RESPONSE: u16 = 22_015;
    type Request = Cs22014;
    type Response = Sc22015;
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AcademyState {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_proficiency: Option<u32>,
    #[serde(default)]
    pub quick_finish_day: u32,
    #[serde(default)]
    pub quick_finishes_used: u32,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub finished_rooms: BTreeSet<u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ship_updates: BTreeMap<u32, Vec<u8>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub world_intimacy: BTreeMap<u32, u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub lessons: BTreeMap<u32, crate::fleet::tactical_lessons::Lesson>,
}

impl AcademyState {
    pub(crate) fn valid(&self) -> bool {
        self.finished_rooms.len() <= MAX_ACADEMY_ROOMS
            && self.ship_updates.len() <= MAX_ACADEMY_SHIPS
            && self.world_intimacy.len() <= MAX_ACADEMY_SHIPS
            && self
                .world_intimacy
                .iter()
                .all(|(id, intimacy)| self.ship_updates.contains_key(id) && *intimacy <= 20_000)
            && self.lessons.len() <= MAX_ACADEMY_ROOMS
            && self.lessons.iter().all(|(room, lesson)| {
                *room == lesson.room_id
                    && lesson.room_id != 0
                    && lesson.ship_id != 0
                    && lesson.skill_pos != 0
                    && lesson.finish_time >= lesson.start_time
            })
            && self
                .ship_updates
                .values()
                .all(|bytes| Shipinfo::decode(bytes.as_slice()).is_ok())
    }
}

fn day_key(now: u32, region: &str) -> u32 {
    let offset = match region {
        "EN" => -7 * 3600,
        "CN" | "TW" => 8 * 3600,
        _ => 9 * 3600,
    };
    ((i64::from(now) + offset).div_euclid(86_400)) as u32
}

pub(crate) fn with_state<R>(
    ctx: &Ctx<'_>,
    commander: Commander,
    f: impl FnOnce(&mut crate::player::document::PlayerDocument) -> Result<R, ()>,
) -> Option<Result<R, ()>> {
    let result = ctx.player_state?.write(Some(commander.0), f)?;
    Some(result.map_err(|error| match error {
        StoreError::Rejected(()) | StoreError::Persist(_) => (),
    }))
}

fn inventory(ctx: &Ctx<'_>, doc: &crate::player::document::PlayerDocument) -> Option<Inventory> {
    Inventory::from_login(ctx.snapshot?.payload(11003)?, ctx.snapshot?.payload(15001)?).map(
        |base| {
            base.effective(
                doc.inventory
                    .as_ref()
                    .unwrap_or(&crate::inventory::ledger::Ledger::default()),
            )
        },
    )
}

pub fn harvest_class_resource(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: Cs22009,
) -> Option<Reply<Sc22010>> {
    let Some(state) = ctx.player_state else {
        return Some(Reply::from(Sc22010 {
            result: 1,
            exp_in_well: 0,
        }));
    };
    let Some((base_inventory, proficiency)) = state.read(Some(commander.0), |doc| {
        let inventory = inventory(ctx, doc)?;
        let academy = Sc22001::decode(ctx.snapshot?.payload(22001)?).ok()?;
        Some((
            inventory,
            doc.academy
                .as_ref()
                .and_then(|state| state.auto_proficiency)
                .unwrap_or(academy.class.proficiency),
        ))
    })?
    else {
        return Some(Reply::from(Sc22010 {
            result: 1,
            exp_in_well: 0,
        }));
    };
    if request.r#type != 0 {
        return Some(Reply::from(Sc22010 {
            result: 1,
            exp_in_well: 0,
        }));
    }
    let available = base_inventory.balance(DropKind::Resource, CLASS_FIELD_RESOURCE);
    let held = base_inventory.balance(DropKind::Item, CLASS_EXP_PACK);
    let count = class_pack_count(available, held);
    if count == 0 || count > u64::from(u32::MAX) {
        return Some(Reply::from(Sc22010 {
            result: 1,
            exp_in_well: 0,
        }));
    }
    let result = with_state(ctx, commander, |doc| {
        let mut ledger = doc.inventory.clone().unwrap_or_default();
        let base_inventory = Inventory::from_login(
            ctx.snapshot.ok_or(())?.payload(11003).ok_or(())?,
            ctx.snapshot.ok_or(())?.payload(15001).ok_or(())?,
        )
        .ok_or(())?;
        ledger = base_inventory
            .spend(
                &ledger,
                &[Cost {
                    kind: DropKind::Resource,
                    id: CLASS_FIELD_RESOURCE,
                    count: count * u64::from(CLASS_EXP_PER_PACK),
                }],
            )
            .map_err(|_| ())?;
        ledger = base_inventory
            .grant(
                &ledger,
                &[Drop {
                    kind: DropKind::Item,
                    id: CLASS_EXP_PACK,
                    count,
                }],
            )
            .map_err(|_| ())?;
        doc.inventory = Some(ledger);
        let remaining = available - count * u64::from(CLASS_EXP_PER_PACK);
        Ok((u32::try_from(remaining).map_err(|_| ())?, proficiency))
    })?;
    match result {
        Ok((remaining, proficiency)) => Some(
            Reply::from(Sc22010 {
                result: 0,
                exp_in_well: proficiency,
            })
            .with_push(
                22_013,
                &Sc22013 {
                    proficiency,
                    exp_in_well: remaining,
                },
            ),
        ),
        Err(()) => Some(Reply::from(Sc22010 {
            result: 1,
            exp_in_well: 0,
        })),
    }
}

fn item_exp(data: &crate::player::gamedata::GameData, id: u32) -> Option<u32> {
    let usage = data.item(id)?.usage_arg.as_ref()?;
    let value = usage
        .as_u64()
        .or_else(|| usage.as_str()?.parse().ok())
        .or_else(|| usage.as_array()?.first()?.as_u64())?;
    u32::try_from(value).ok().filter(|n| *n > 0)
}

pub(crate) fn ship_from_state(
    ctx: &Ctx<'_>,
    commander: Commander,
    ship_id: u32,
) -> Option<Shipinfo> {
    let snapshot = ctx.snapshot?;
    ctx.player_state?.read(Some(commander.0), |doc| {
        ship_in_document(ctx, snapshot, doc, ship_id)
    })?
}

fn ship_in_document(
    ctx: &Ctx<'_>,
    snapshot: &crate::login::snapshot::Snapshot,
    doc: &crate::player::document::PlayerDocument,
    ship_id: u32,
) -> Option<Shipinfo> {
    let bytes = crate::login::roster::Roster::new(snapshot, ctx.grant, doc).ship_bytes(ship_id)?;
    let bytes = crate::login::snapshot::normalize_snapshot_ship(&bytes)?;
    let mut wire = crate::wire::WireMessage::parse(&bytes)?;
    if let Some(academy) = &doc.academy {
        apply_ship_update(&mut wire, academy);
    }
    Shipinfo::decode(wire.encode().as_slice()).ok()
}

pub(crate) fn add_ship_exp(
    ship: &mut Shipinfo,
    gained: u32,
    data: &crate::player::gamedata::GameData,
) -> Option<()> {
    let ur = data
        .ship_statistics(ship.template_id)
        .and_then(|row| row.rarity)
        == Some(6);
    let (level, exp) = train_exp(ship.level, ship.exp, ship.max_level, gained, |level| {
        let row = data.ship_level(level)?;
        if ur { row.exp_ur.or(row.exp) } else { row.exp }
    })?;
    ship.level = level;
    ship.exp = exp;
    Some(())
}

fn train_exp(
    mut level: u32,
    current_exp: u32,
    max_level: u32,
    gained: u32,
    mut needed_for: impl FnMut(u32) -> Option<u32>,
) -> Option<(u32, u32)> {
    let mut exp = u64::from(current_exp).checked_add(u64::from(gained))?;
    while level < max_level {
        let needed = needed_for(level)?;
        if exp < u64::from(needed) {
            break;
        }
        exp -= u64::from(needed);
        level += 1;
    }
    Some((level, u32::try_from(exp).ok()?))
}

#[cfg(test)]
fn train_skill_exp(
    mut level: u32,
    current_exp: u32,
    max_level: u32,
    gained: u32,
) -> Option<(u32, u32)> {
    let mut exp = u64::from(current_exp).checked_add(u64::from(gained))?;
    while level < max_level {
        let needed = *SKILL_LEVEL_EXP.get(level.checked_sub(1)? as usize)?;
        if exp < u64::from(needed) {
            break;
        }
        exp -= u64::from(needed);
        level += 1;
    }
    if level >= max_level {
        exp = 0;
    }
    Some((level, u32::try_from(exp).ok()?))
}

fn class_pack_count(available_exp: u64, owned_packs: u64) -> u64 {
    (available_exp / u64::from(CLASS_EXP_PER_PACK))
        .min(CLASS_EXP_PACK_CAP.saturating_sub(owned_packs))
}

fn quick_finish_available(used: u32) -> bool {
    used < MAX_DAILY_QUICK_FINISHES
}

pub fn use_ship_exp_books(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: Cs22011,
) -> Option<Sc22012> {
    let Some(state) = ctx.player_state else {
        return Some(Sc22012 { result: 1 });
    };
    let Some(snapshot) = ctx.snapshot else {
        return Some(Sc22012 { result: 1 });
    };
    let owned = state.read(Some(commander.0), |doc| {
        crate::login::roster::Roster::new(snapshot, ctx.grant, doc)
            .owned_ids()
            .contains(&request.ship_id)
    })?;
    let Some(data) = ctx.gamedata else {
        return Some(Sc22012 { result: 1 });
    };
    let Some(mut ship) = owned
        .then(|| ship_from_state(ctx, commander, request.ship_id))
        .flatten()
    else {
        return Some(Sc22012 { result: 1 });
    };
    if ship.level >= ship.max_level || request.books.is_empty() {
        return Some(Sc22012 { result: 1 });
    }
    let book_ids: BTreeSet<_> = data.ship_exp_book_ids().into_iter().collect();
    let mut costs = Vec::new();
    let mut gained = 0u32;
    for book in &request.books {
        let Some(per_book) = book_ids
            .contains(&book.id)
            .then(|| item_exp(data, book.id))
            .flatten()
        else {
            return Some(Sc22012 { result: 1 });
        };
        if book.num == 0 {
            return Some(Sc22012 { result: 1 });
        }
        let Some(exp) = per_book.checked_mul(book.num) else {
            return Some(Sc22012 { result: 1 });
        };
        let Some(total) = gained.checked_add(exp) else {
            return Some(Sc22012 { result: 1 });
        };
        gained = total;
        costs.push(Cost {
            kind: DropKind::Item,
            id: book.id,
            count: u64::from(book.num),
        });
    }
    if gained == 0 || add_ship_exp(&mut ship, gained, data).is_none() {
        return Some(Sc22012 { result: 1 });
    }
    let result = with_state(ctx, commander, |doc| {
        let base = Inventory::from_login(
            snapshot.payload(11003).ok_or(())?,
            snapshot.payload(15001).ok_or(())?,
        )
        .ok_or(())?;
        let current = doc.inventory.clone().unwrap_or_default();
        let ledger = base.spend(&current, &costs).map_err(|_| ())?;
        doc.inventory = Some(ledger);
        let academy = doc.academy.get_or_insert_with(AcademyState::default);
        academy.ship_updates.insert(ship.id, ship.encode_to_vec());
        if !academy.valid() {
            return Err(());
        }
        Ok(())
    })?;
    Some(Sc22012 {
        result: u32::from(result.is_err()),
    })
}

pub fn quick_finish_lesson(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: Cs22014,
) -> Option<Sc22015> {
    let Some(snapshot) = ctx.snapshot else {
        return Some(Sc22015 { result: 1 });
    };
    let Some(bytes) = snapshot.payload(22001) else {
        return Some(Sc22015 { result: 1 });
    };
    let Ok(academy_snapshot) = Sc22001::decode(bytes) else {
        return Some(Sc22015 { result: 1 });
    };
    let now = ctx.clock.unix_seconds();
    let result = with_state(ctx, commander, |doc| {
        let saved = doc
            .academy
            .as_ref()
            .and_then(|a| a.lessons.get(&request.roomid));
        let lesson = saved
            .map(|lesson| lesson.to_proto())
            .or_else(|| {
                academy_snapshot
                    .skill_class_list
                    .iter()
                    .find(|lesson| lesson.room_id == request.roomid)
                    .cloned()
            })
            .ok_or(())?;
        let mut ship = ship_in_document(ctx, snapshot, doc, lesson.ship_id).ok_or(())?;
        let skill_index = ship
            .skill_id_list
            .iter()
            .position(|skill| skill.skill_id == lesson.skill_pos)
            .or_else(|| {
                saved
                    .is_none()
                    .then(|| lesson.skill_pos.checked_sub(1))
                    .flatten()
                    .map(|i| i as usize)
            })
            .ok_or(())?;
        let skill = ship.skill_id_list.get_mut(skill_index).ok_or(())?;
        let data = ctx.gamedata.ok_or(())?;
        let max = data.skill(skill.skill_id).ok_or(())?.max_level;
        (skill.skill_lv, skill.skill_exp) = crate::fleet::tactical_lessons::advance_skill(
            skill.skill_lv,
            max,
            u64::from(skill.skill_exp) + u64::from(lesson.exp),
            |level| crate::fleet::tactical_lessons::skill_exp_needed(data, level),
        )
        .ok_or(())?;
        let entry = doc.academy.get_or_insert_with(AcademyState::default);
        let today = day_key(now, &doc.region);
        if entry.quick_finish_day != today {
            entry.quick_finish_day = today;
            entry.quick_finishes_used = if entry.quick_finishes_used == 0 {
                academy_snapshot.daily_finish_buff_cnt
            } else {
                0
            };
        }
        if !quick_finish_available(entry.quick_finishes_used)
            || entry.finished_rooms.contains(&request.roomid)
        {
            return Err(());
        }
        entry.quick_finishes_used += 1;
        entry.finished_rooms.insert(request.roomid);
        entry.lessons.remove(&request.roomid);
        entry.ship_updates.insert(ship.id, ship.encode_to_vec());
        if !entry.valid() {
            return Err(());
        }
        Ok(())
    })?;
    Some(Sc22015 {
        result: u32::from(result.is_err()),
    })
}

pub fn router(router: Router) -> Router {
    router
        .authed_with_pushes::<HarvestClassResource, _>(harvest_class_resource)
        .authed::<UseShipExpBooks, _>(use_ship_exp_books)
        .authed::<QuickFinishLesson, _>(quick_finish_lesson)
}

pub(crate) fn apply_ship_update(ship: &mut crate::wire::WireMessage, state: &AcademyState) -> bool {
    use crate::wire::{WireField, WireMessage, WireValue};

    let Some(update) = ship
        .last_varint(1)
        .and_then(|id| u32::try_from(id).ok())
        .and_then(|id| state.ship_updates.get(&id))
        .and_then(|bytes| Shipinfo::decode(bytes.as_slice()).ok())
    else {
        return false;
    };
    ship.set_varint(3, u64::from(update.level));
    ship.set_varint(4, u64::from(update.exp));
    if let Some(&intimacy) = state.world_intimacy.get(&update.id) {
        ship.set_varint(11, u64::from(intimacy));
    }
    if ship.last_varint(2) == Some(u64::from(update.template_id)) {
        ship.fields.retain(|field| field.tag != 10);
        ship.fields
            .extend(update.skill_id_list.iter().map(|skill| WireField {
                tag: 10,
                value: WireValue::LengthDelimited(skill.encode_to_vec()),
            }));
        return true;
    }
    for field in ship.fields.iter_mut().filter(|field| field.tag == 10) {
        let skill_id = field
            .value
            .as_bytes()
            .and_then(WireMessage::parse)
            .and_then(|skill| skill.last_varint(1));
        if let Some(skill) = update
            .skill_id_list
            .iter()
            .find(|skill| Some(u64::from(skill.skill_id)) == skill_id)
        {
            *field = WireField {
                tag: 10,
                value: WireValue::LengthDelimited(skill.encode_to_vec()),
            };
        }
    }
    true
}

pub(crate) fn project_ship_updates(payload: &[u8], state: &AcademyState) -> Option<Vec<u8>> {
    use crate::wire::{WireMessage, WireValue};

    if state.ship_updates.is_empty() {
        return Some(payload.to_vec());
    }
    let mut message = WireMessage::parse(payload)?;
    for field in message.fields.iter_mut().filter(|field| field.tag == 1) {
        let Some(mut ship) = field.value.as_bytes().and_then(WireMessage::parse) else {
            continue;
        };
        if apply_ship_update(&mut ship, state) {
            field.value = WireValue::LengthDelimited(ship.encode());
        }
    }
    Some(message.encode())
}

pub(crate) fn project_academy(
    payload: &[u8],
    state: &AcademyState,
    region: &str,
    now: u32,
) -> Option<Vec<u8>> {
    let mut message = Sc22001::decode(payload).ok()?;
    if let Some(proficiency) = state.auto_proficiency {
        message.class.proficiency = proficiency;
    }
    for lesson in state.lessons.values() {
        message
            .skill_class_list
            .retain(|entry| entry.room_id != lesson.room_id);
        message.skill_class_list.push(lesson.to_proto());
    }
    message
        .skill_class_list
        .retain(|lesson| !state.finished_rooms.contains(&lesson.room_id));
    if state.quick_finish_day == day_key(now, region) {
        message.daily_finish_buff_cnt = state.quick_finishes_used;
    } else if state.quick_finishes_used != 0 {
        message.daily_finish_buff_cnt = 0;
    }
    Some(message.encode_to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ship_update_keeps_legacy_state_and_other_ships_on_login() {
        use crate::wire::{WireField, WireMessage, WireValue};

        let original = |id| {
            let mut ship = WireMessage::default();
            ship.set_varint(1, id);
            ship.set_varint(3, 1);
            ship.set_length_delimited(7, vec![8, 1]);
            ship.set_varint(99, 7);
            ship.encode()
        };
        let message = WireMessage {
            fields: [1, 2]
                .into_iter()
                .map(|id| WireField {
                    tag: 1,
                    value: WireValue::LengthDelimited(original(id)),
                })
                .collect(),
        };
        let state = AcademyState {
            ship_updates: BTreeMap::from([(
                1,
                Shipinfo {
                    id: 1,
                    level: 2,
                    exp: 300,
                    ..Default::default()
                }
                .encode_to_vec(),
            )]),
            ..Default::default()
        };
        let projected = project_ship_updates(&message.encode(), &state).unwrap();
        let projected = WireMessage::parse(&projected).unwrap();
        let mut ships = projected.repeated(1).filter_map(WireValue::as_bytes);
        let updated = WireMessage::parse(ships.next().unwrap()).unwrap();
        assert_eq!(updated.varint(3), Some(2));
        assert_eq!(updated.varint(4), Some(300));
        assert_eq!(updated.length_delimited(7), Some(&[8, 1][..]));
        assert_eq!(updated.varint(99), Some(7));
        assert_eq!(ships.next().unwrap(), original(2));
    }

    #[test]
    fn class_field_harvest_respects_pack_size_and_bag_cap() {
        assert_eq!(class_pack_count(9_999, 0), 3);
        assert_eq!(class_pack_count(90_000, 2_999), 1);
        assert_eq!(class_pack_count(90_000, 3_000), 0);
    }

    #[test]
    fn ship_book_exp_applies_level_thresholds_and_keeps_remainder() {
        let (level, exp) = train_exp(1, 40, 3, 260, |level| match level {
            1 => Some(100),
            2 => Some(150),
            _ => None,
        })
        .unwrap();
        assert_eq!((level, exp), (3, 50));
    }

    #[test]
    fn lesson_exp_levels_skills_and_discards_excess_at_cap() {
        assert_eq!(train_skill_exp(1, 80, 4, 550), Some((3, 330)));
        assert_eq!(train_skill_exp(9, 5_000, 10, 9_000), Some((10, 0)));
    }

    #[test]
    fn server_day_offsets_follow_region_clock() {
        let ts = 1_700_000_000;
        assert_eq!(day_key(ts, "JP"), day_key(ts + 16 * 3600, "EN"));
    }

    #[test]
    fn quick_finish_uses_lua_count_as_already_used() {
        assert!(quick_finish_available(0));
        assert!(!quick_finish_available(1));
    }
}
