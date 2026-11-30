use crate::{
    login::roster::Roster,
    network::router::{Commander, Ctx},
    packet::Packet,
    player::document::PlayerDocument,
    proto,
};
use prost::Message;
use serde::{Deserialize, Serialize};

const RESULT_OK: u32 = 0;
const RESULT_FAILED: u32 = 1;
const MAX_NAME_CHARS: usize = 20;
const MAX_FLOORS: u32 = 2;
const MAX_DORM_LEVEL: u32 = 4;
const MAX_SHIPS_PER_FLOOR: usize = 6;
const TRAINING_INTERVAL_SECONDS: u32 = 15 * 60;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BackyardState {
    pub snapshot: Vec<u8>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub ship_intimacy: std::collections::BTreeMap<u32, u32>,
}

impl BackyardState {
    pub fn valid(&self) -> bool {
        if self.snapshot.len() > crate::player::store::MAX_STATE_BYTES {
            return false;
        }
        let Ok(snapshot) = proto::Sc19001::decode(self.snapshot.as_slice()) else {
            return false;
        };
        if snapshot.floor_num > MAX_FLOORS
            || snapshot.exp_pos as usize > MAX_SHIPS_PER_FLOOR
            || snapshot.ship_list.len() > MAX_FLOORS as usize * MAX_SHIPS_PER_FLOOR
            || snapshot.furniture_put_list.len() > MAX_FLOORS as usize
        {
            return false;
        }
        let mut ship_ids = std::collections::BTreeSet::new();
        let ships_valid = snapshot.ship_list.iter().all(|ship| {
            (1..=MAX_FLOORS).contains(&ship.floor)
                && (snapshot.floor_num == 0 || ship.floor <= snapshot.floor_num)
                && ship.id != 0
                && ship_ids.insert(ship.id)
        });
        let mut floors = std::collections::BTreeSet::new();
        ships_valid
            && self
                .ship_intimacy
                .iter()
                .all(|(id, intimacy)| *id != 0 && *intimacy <= 100_000)
            && snapshot.furniture_put_list.iter().all(|floor| {
                (1..=MAX_FLOORS).contains(&floor.floor)
                    && floors.insert(floor.floor)
                    && floor.furniture_put_list.len()
                        <= crate::backyard::layout::MAX_PLACED_FURNITURE
                    && floor.furniture_put_list.iter().all(|furniture| {
                        furniture.id.parse::<u32>().is_ok_and(|id| id != 0)
                            && furniture
                                .child
                                .iter()
                                .all(|child| child.id.parse::<u32>().is_ok_and(|id| id != 0))
                    })
            })
    }
}

pub struct AddShip;
impl Packet for AddShip {
    const REQUEST: u16 = 19002;
    const RESPONSE: u16 = 19003;
    type Request = proto::Cs19002;
    type Response = proto::Sc19003;
}

pub struct Rename;
impl Packet for Rename {
    const REQUEST: u16 = 19016;
    const RESPONSE: u16 = 19017;
    type Request = proto::Cs19016;
    type Response = proto::Sc19017;
}

pub fn project_snapshot(bytes: &[u8]) -> Option<Vec<u8>> {
    if bytes.len() > crate::player::store::MAX_STATE_BYTES {
        return None;
    }
    let snapshot = proto::Sc19001::decode(bytes).ok()?;
    Some(snapshot.encode_to_vec())
}

pub(crate) fn add_starter_furniture(
    dorm: &mut proto::Sc19001,
    data: &crate::player::gamedata::GameData,
) {
    for id in data.starter_furniture() {
        if !dorm.furniture_id_list.iter().any(|row| row.id == id) {
            dorm.furniture_id_list.push(proto::Furnitureinfo {
                id,
                count: 1,
                get_time: None,
            });
        }
    }
}

pub(crate) fn expand_area(ctx: &Ctx<'_>, doc: &mut PlayerDocument) -> Option<()> {
    let mut dorm = read_snapshot(ctx, doc)?;
    if dorm.lv >= MAX_DORM_LEVEL {
        return None;
    }
    let next_level = dorm.lv + 1;
    ctx.gamedata?
        .backyard_config("dorm_data_template", next_level)?;
    dorm.lv = next_level;
    save_snapshot(doc, &dorm);
    Some(())
}

pub(crate) fn add_food(ctx: &Ctx<'_>, doc: &mut PlayerDocument, food: u32) -> Option<()> {
    let mut dorm = read_snapshot(ctx, doc)?;
    let capacity = ctx
        .gamedata?
        .backyard_config("dorm_data_template", dorm.lv)?
        .get("capacity")?
        .as_u64()? as u32;
    dorm.food = dorm
        .food
        .saturating_add(food)
        .min(capacity + dorm.food_max_increase);
    save_snapshot(doc, &dorm);
    Some(())
}

pub(crate) fn read_snapshot(ctx: &Ctx<'_>, doc: &PlayerDocument) -> Option<proto::Sc19001> {
    if let Some(state) = &doc.backyard {
        if !state.valid() {
            return None;
        }
        proto::Sc19001::decode(state.snapshot.as_slice()).ok()
    } else {
        proto::Sc19001::decode(ctx.snapshot?.payload(19001)?).ok()
    }
}

pub(crate) fn read_snapshot_for_harvest(
    ctx: &Ctx<'_>,
    doc: &PlayerDocument,
) -> Option<proto::Sc19001> {
    read_snapshot(ctx, doc)
}

pub(crate) fn save_snapshot(doc: &mut PlayerDocument, snapshot: &proto::Sc19001) {
    doc.backyard = Some(BackyardState {
        snapshot: snapshot.encode_to_vec(),
        ship_intimacy: doc
            .backyard
            .as_ref()
            .map(|state| state.ship_intimacy.clone())
            .unwrap_or_default(),
    });
}

pub fn add_ship(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs19002,
) -> Option<proto::Sc19003> {
    let snapshot = ctx.snapshot?;
    let state = ctx.player_state?;
    let result = state.write(Some(commander.0), |doc| {
        let Some(mut dorm) = read_snapshot(ctx, doc) else {
            return Ok::<u32, ()>(RESULT_FAILED);
        };
        let owned = Roster::new(snapshot, ctx.grant, doc)
            .owned_ids()
            .contains(&request.ship_id);
        let floor = request.r#type;
        let floor_open = floor == 1 || (floor == 2 && dorm.floor_num >= 2);
        let occupied = dorm
            .ship_list
            .iter()
            .filter(|ship| ship.floor == floor)
            .count();
        let eligible = request.ship_id != 0
            && (floor == 1 || floor == 2)
            && floor_open
            && owned
            && !dorm.ship_list.iter().any(|ship| ship.id == request.ship_id)
            && usize::try_from(dorm.exp_pos).is_ok_and(|slots| occupied < slots)
            && usize::try_from(dorm.exp_pos).is_ok_and(|slots| slots <= MAX_SHIPS_PER_FLOOR)
            && dorm.floor_num <= MAX_FLOORS;
        if !eligible {
            return Ok::<u32, ()>(RESULT_FAILED);
        }
        let ship = Roster::new(snapshot, ctx.grant, doc).ship(request.ship_id);
        let Some(ship) = ship else {
            return Ok::<u32, ()>(RESULT_FAILED);
        };
        dorm.ship_list.push(proto::ShipinfoInDorm {
            id: ship.id,
            floor,
            pop_icon: 0,
            pop_intimacy: 0,
            tid: ship.template_id,
            skin_id: ship.current_skin_id,
        });
        if floor == 1 && occupied == 0 {
            dorm.load_time = ctx.clock.unix_seconds();
            dorm.next_timestamp = ctx
                .clock
                .unix_seconds()
                .saturating_add(TRAINING_INTERVAL_SECONDS);
        }
        super::pop::seed_ticks(doc, &dorm, ctx.clock.unix_seconds().max(1));
        save_snapshot(doc, &dorm);
        Ok::<u32, ()>(RESULT_OK)
    });
    Some(proto::Sc19003 {
        result: result
            .map(|result| result.unwrap_or(RESULT_FAILED))
            .unwrap_or(RESULT_FAILED),
    })
}

pub fn rename(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs19016,
) -> Option<proto::Sc19017> {
    let state = ctx.player_state?;
    let valid_name = !request.name.trim().is_empty()
        && request.name.chars().count() <= MAX_NAME_CHARS
        && !request.name.chars().any(char::is_control);
    let result = if valid_name {
        state
            .write(Some(commander.0), |doc| {
                let Some(mut dorm) = read_snapshot(ctx, doc) else {
                    return Ok::<u32, ()>(RESULT_FAILED);
                };
                dorm.name = request.name.clone();
                save_snapshot(doc, &dorm);
                Ok::<u32, ()>(RESULT_OK)
            })
            .map(|result| result.unwrap_or(RESULT_FAILED))
            .unwrap_or(RESULT_FAILED)
    } else {
        RESULT_FAILED
    };
    Some(proto::Sc19017 { result })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intimacy_history_can_exceed_the_number_of_dorm_slots() {
        let mut dorm = proto::Sc19001 {
            floor_num: 2,
            exp_pos: 6,
            ship_list: vec![proto::ShipinfoInDorm {
                id: 13,
                floor: 1,
                ..Default::default()
            }],
            ..Default::default()
        };
        let mut state = BackyardState {
            snapshot: dorm.encode_to_vec(),
            ship_intimacy: (1..=13).map(|id| (id, 5100)).collect(),
        };
        assert!(state.valid());
        dorm.ship_list = (1..=13)
            .map(|id| proto::ShipinfoInDorm {
                id,
                floor: if id <= 6 { 1 } else { 2 },
                ..Default::default()
            })
            .collect();
        state.snapshot = dorm.encode_to_vec();
        assert!(!state.valid());
    }

    #[test]
    fn dorm_name_validation_matches_client_length_and_blank_rules() {
        let valid = |name: &str| {
            !name.trim().is_empty()
                && name.chars().count() <= MAX_NAME_CHARS
                && !name.chars().any(char::is_control)
        };
        assert!(valid("鎮守府の寮"));
        assert!(valid("abcdefghijklmnopqrst"));
        assert!(!valid(""));
        assert!(!valid("  "));
        assert!(!valid("abcdefghijklmnopqrstu"));
        assert!(!valid("line\nbreak"));
    }
}
