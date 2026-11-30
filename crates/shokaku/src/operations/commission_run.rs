use crate::{
    inventory::ledger::{Cost, Drop, DropKind, Inventory},
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{self, Sc13002},
};
use prost::Message;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

pub const COMMISSION_MAX_SHIPS: usize = 6;
pub const UNKNOWN_RANGE_REWARD_USES_MINIMUM: bool = true;
const GREAT_SUCCESS_PERCENT: u32 = 10;
const DAILY_INITIAL_OFFERS: u32 = 4;
const DAILY_RESOURCE_OFFERS: u32 = 10;
const SERVER_DAY_OFFSET_SECONDS: u32 = 9 * 3600;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommissionDaily {
    pub day: u32,
    pub drawn: u32,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommissionRun {
    pub finish_time: u32,
    pub ship_ids: Vec<u32>,
    #[serde(default)]
    pub completed: bool,
    #[serde(default)]
    pub offered: bool,
}

pub struct Start;
impl Packet for Start {
    const REQUEST: u16 = 13_003;
    const RESPONSE: u16 = 13_004;
    type Request = proto::Cs13003;
    type Response = proto::Sc13004;
}

pub struct Finish;
impl Packet for Finish {
    const REQUEST: u16 = 13_005;
    const RESPONSE: u16 = 13_006;
    type Request = proto::Cs13005;
    type Response = proto::Sc13006;
}

pub fn projected_events(
    payload: &[u8],
    doc: &crate::player::document::PlayerDocument,
) -> Option<Vec<u8>> {
    let legacy = super::commission_start::project(
        payload,
        &doc.commission_starts,
        &doc.commission_cancellations,
        &doc.commission_finished,
        &doc.commission_offers,
    )?;
    project(&legacy, &doc.commission_runs)
}

pub fn project(payload: &[u8], runs: &BTreeMap<u32, CommissionRun>) -> Option<Vec<u8>> {
    let mut state = Sc13002::decode(payload).ok()?;
    state
        .collection_list
        .retain(|event| !runs.get(&event.id).is_some_and(|run| run.completed));
    for event in &mut state.collection_list {
        if let Some(run) = runs.get(&event.id) {
            event.finish_time = run.finish_time;
            event.ship_id_list.clone_from(&run.ship_ids);
        }
    }
    for (&id, run) in runs {
        if run.offered
            && !run.completed
            && !state.collection_list.iter().any(|event| event.id == id)
        {
            state.collection_list.push(proto::Collectioninfo {
                id,
                finish_time: run.finish_time,
                over_time: 0,
                ship_id_list: run.ship_ids.clone(),
            });
        }
    }
    Some(state.encode_to_vec())
}

fn number(row: &Value, name: &str) -> Option<u32> {
    u32::try_from(row.get(name)?.as_u64()?).ok()
}

fn roster_ship(roster: &crate::login::roster::Roster<'_>, id: u32) -> Option<proto::Shipinfo> {
    let bytes = crate::login::snapshot::normalize_snapshot_ship(&roster.ship_bytes(id)?)?;
    proto::Shipinfo::decode(bytes.as_slice()).ok()
}

fn active_events(payload: &[u8]) -> Option<Sc13002> {
    Sc13002::decode(payload).ok()
}

pub fn start(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs13003,
) -> Option<proto::Sc13004> {
    let snapshot = ctx.snapshot?;
    let config = ctx.gamedata?;
    let rows = &config.collection_templates;
    let row = rows.get(&request.id);
    let inventory = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    let event_payload = snapshot.payload(13002)?.to_vec();
    let now = ctx.clock.unix_seconds();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let row = row.ok_or(())?;
        let event_state =
            active_events(&projected_events(&event_payload, doc).ok_or(())?).ok_or(())?;
        let event = event_state
            .collection_list
            .iter()
            .find(|event| event.id == request.id)
            .ok_or(())?;
        if event.finish_time != 0 || (event.over_time != 0 && event.over_time <= now) {
            return Err(());
        }
        let ship_num = number(row, "ship_num").ok_or(())? as usize;
        let ship_lv = number(row, "ship_lv").unwrap_or(1);
        let collect_time = number(row, "collect_time").unwrap_or(60);
        let oil = number(row, "oil").unwrap_or(0);
        let ship_types = row
            .get("ship_type")
            .and_then(Value::as_array)
            .ok_or(())?
            .iter()
            .map(|value| u32::try_from(value.as_u64()?).ok())
            .collect::<Option<Vec<_>>>()
            .ok_or(())?;
        if request.ship_id_list.len() < ship_num
            || request.ship_id_list.len() > COMMISSION_MAX_SHIPS
        {
            return Err(());
        }
        let unique = request
            .ship_id_list
            .iter()
            .copied()
            .collect::<BTreeSet<_>>();
        if unique.len() != request.ship_id_list.len() {
            return Err(());
        }
        let running = event_state
            .collection_list
            .iter()
            .filter(|event| event.finish_time != 0)
            .count();
        if running >= event_state.max_team as usize {
            return Err(());
        }
        let mut busy = BTreeSet::new();
        for active in event_state
            .collection_list
            .iter()
            .filter(|event| event.finish_time != 0)
        {
            busy.extend(active.ship_id_list.iter().copied());
        }
        let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
        let mut enough_level = false;
        for id in &request.ship_id_list {
            if busy.contains(id) {
                return Err(());
            }
            let ship = roster_ship(&roster, *id).ok_or(())?;
            let level = doc
                .academy
                .as_ref()
                .and_then(|state| state.ship_updates.get(id))
                .and_then(|bytes| proto::Shipinfo::decode(bytes.as_slice()).ok())
                .map_or(ship.level, |ship| ship.level);
            let ship_type = config
                .ship(ship.template_id)
                .and_then(|row| row.kind)
                .ok_or(())?;
            if !ship_types.contains(&ship_type) {
                return Err(());
            }
            enough_level |= level >= ship_lv;
        }
        if !enough_level {
            return Err(());
        }
        let ledger = doc.inventory.clone().unwrap_or_default();
        let ledger = if oil == 0 {
            ledger
        } else {
            inventory
                .spend(
                    &ledger,
                    &[Cost {
                        kind: DropKind::Resource,
                        id: 2,
                        count: u64::from(oil),
                    }],
                )
                .map_err(|_| ())?
        };
        doc.inventory = Some(ledger);
        doc.commission_cancellations.remove(&request.id);
        doc.commission_starts.remove(&request.id);
        doc.commission_runs.insert(
            request.id,
            CommissionRun {
                finish_time: now.saturating_add(collect_time),
                ship_ids: request.ship_id_list.clone(),
                completed: false,
                offered: doc
                    .commission_runs
                    .get(&request.id)
                    .is_some_and(|run| run.offered),
            },
        );
        Ok::<_, ()>(())
    })?;
    Some(proto::Sc13004 {
        result: u32::from(result.is_err()),
    })
}

fn reward_entries(row: &Value, resources: &BTreeMap<u32, Value>) -> Vec<proto::Dropinfo> {
    let resource_ids = resources
        .iter()
        .filter_map(|(&id, row)| {
            let item_id = u32::try_from(row.get("itemid")?.as_u64()?).ok()?;
            Some((item_id, id))
        })
        .collect::<BTreeMap<_, _>>();
    row.get("drop_display")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|drop| {
            let mut kind = number(drop, "type")?;
            let mut id = number(drop, "id")?;
            if id == 59000 {
                return None;
            }
            if kind == 2
                && let Some(resource_id) = resource_ids.get(&id)
            {
                kind = 1;
                id = *resource_id;
            }
            let value = drop.get("nums")?;
            let count = value
                .as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .or_else(|| {
                    let text = value.as_str()?;
                    let first = text.split(['~', '+']).next()?.parse::<u32>().ok()?;
                    Some(first)
                })?;
            (count > 0).then_some(proto::Dropinfo {
                r#type: kind,
                id,
                number: count,
            })
        })
        .collect()
}

fn ledger_drops(drops: &[proto::Dropinfo]) -> Vec<Drop> {
    drops
        .iter()
        .filter_map(|drop| {
            let kind = match drop.r#type {
                1 => DropKind::Resource,
                2 => DropKind::Item,
                other => DropKind::Unsupported(other),
            };
            matches!(kind, DropKind::Resource | DropKind::Item).then_some(Drop {
                kind,
                id: drop.id,
                count: u64::from(drop.number),
            })
        })
        .collect()
}

fn next_commission(
    templates: &BTreeMap<u32, Value>,
    row: &Value,
    finished: u32,
    level: u32,
    existing: &Sc13002,
    random: u32,
    daily_drawn: u32,
) -> Option<u32> {
    let kind = number(row, "type")?;
    if kind == 0 || kind == 5 || number(row, "time").unwrap_or(0) != 0 {
        return None;
    }
    let candidates: Vec<u32> = templates
        .iter()
        .filter_map(|(&id, candidate)| {
            let candidate_kind = number(candidate, "type")?;
            let matches = if [1, 4, 6].contains(&kind) {
                if daily_drawn < DAILY_RESOURCE_OFFERS {
                    [4, 6].contains(&candidate_kind)
                } else {
                    candidate_kind == 1
                }
            } else {
                candidate_kind == kind
            };
            (matches
                && id != finished
                && number(candidate, "lv").unwrap_or(1) <= level
                && number(candidate, "time").unwrap_or(0) == 0
                && !existing.collection_list.iter().any(|event| event.id == id))
            .then_some(id)
        })
        .collect();
    (!candidates.is_empty()).then(|| candidates[random as usize % candidates.len()])
}

pub fn finish(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs13005,
) -> Option<proto::Sc13006> {
    let snapshot = ctx.snapshot?;
    let config = ctx.gamedata?;
    let inventory = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    let event_payload = snapshot.payload(13002)?;
    let now = ctx.clock.unix_seconds();
    let level = proto::Sc11003::decode(snapshot.payload(11003)?).ok()?.level;
    let mut entropy = [0; 8];
    let _ = getrandom::fill(&mut entropy);
    let random = u64::from_le_bytes(entropy);
    let mut reply = proto::Sc13006 {
        result: 1,
        exp: 0,
        drop_list: Vec::new(),
        new_collection: Vec::new(),
        is_cri: 0,
    };
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let row = config.collection_templates.get(&request.id).ok_or(())?;
        let run = doc
            .commission_runs
            .get(&request.id)
            .cloned()
            .or_else(|| {
                if doc.commission_cancellations.contains(&request.id) {
                    return None;
                }
                let event = active_events(&projected_events(event_payload, doc)?)?
                    .collection_list
                    .into_iter()
                    .find(|event| event.id == request.id)?;
                Some(CommissionRun {
                    finish_time: event.finish_time,
                    ship_ids: event.ship_id_list.clone(),
                    completed: false,
                    offered: false,
                })
            })
            .ok_or(())?;
        if run.completed || run.finish_time == 0 || run.finish_time > now {
            return Err(());
        }
        let great = random % 100 < u64::from(GREAT_SUCCESS_PERCENT);
        let mut drops = reward_entries(row, &config.player_resources);
        if great && let Some(special) = row.get("special_drop") {
            let special_row = serde_json::json!({"drop_display": [{
                "type": number(special, "type"), "id": number(special, "id"), "nums": 1
            }]});
            drops.extend(reward_entries(&special_row, &config.player_resources));
        }
        let ledger = doc.inventory.clone().unwrap_or_default();
        let next_ledger = inventory
            .grant(&ledger, &ledger_drops(&drops))
            .map_err(|_| ())?;
        let exp = number(row, "exp").unwrap_or(0);
        let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
        let mut updated_ships = Vec::new();
        for id in &run.ship_ids {
            let mut ship = doc
                .academy
                .as_ref()
                .and_then(|academy| academy.ship_updates.get(id))
                .and_then(|bytes| proto::Shipinfo::decode(bytes.as_slice()).ok())
                .or_else(|| roster_ship(&roster, *id))
                .ok_or(())?;
            crate::fleet::naval_academy::add_ship_exp(&mut ship, exp, config).ok_or(())?;
            updated_ships.push(ship);
        }
        let academy = doc.academy.get_or_insert_with(Default::default);
        for ship in updated_ships {
            academy.ship_updates.insert(ship.id, ship.encode_to_vec());
        }
        doc.inventory = Some(next_ledger);
        crate::ship::meta_character::record_training(ctx, doc, |rule| {
            u32::from(rule["sub_type"].as_u64() == Some(80))
        });
        doc.commission_runs.insert(
            request.id,
            CommissionRun {
                finish_time: 0,
                ship_ids: Vec::new(),
                completed: true,
                offered: false,
            },
        );
        let existing = active_events(&projected_events(event_payload, doc).ok_or(())?).ok_or(())?;
        let day = now.saturating_add(SERVER_DAY_OFFSET_SECONDS) / 86_400;
        let daily = doc.commission_daily.get_or_insert(CommissionDaily {
            day,
            drawn: DAILY_INITIAL_OFFERS,
        });
        if daily.day != day {
            *daily = CommissionDaily {
                day,
                drawn: DAILY_INITIAL_OFFERS,
            };
        }
        let drawn = daily.drawn;
        if let Some(id) = next_commission(
            &config.collection_templates,
            row,
            request.id,
            level,
            &existing,
            (random >> 32) as u32,
            drawn,
        ) {
            if [1, 4, 6].contains(&number(row, "type").unwrap_or(0)) {
                daily.drawn = daily.drawn.saturating_add(1);
            }
            doc.commission_runs.insert(
                id,
                CommissionRun {
                    finish_time: 0,
                    ship_ids: Vec::new(),
                    completed: false,
                    offered: true,
                },
            );
            doc.commission_cancellations.remove(&id);
            reply.new_collection.push(proto::Collectioninfo {
                id,
                finish_time: 0,
                over_time: 0,
                ship_id_list: Vec::new(),
            });
        }
        reply.exp = number(row, "exp").unwrap_or(0);
        reply.drop_list = drops;
        reply.is_cri = u32::from(great);
        Ok::<_, ()>(())
    })?;
    reply.result = u32::from(result.is_err());
    Some(reply)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projection_restores_running_commission_fields() {
        let source = Sc13002 {
            max_team: 2,
            collection_list: vec![proto::Collectioninfo {
                id: 101,
                finish_time: 0,
                over_time: 0,
                ship_id_list: Vec::new(),
            }],
        }
        .encode_to_vec();
        let projected = Sc13002::decode(
            project(
                &source,
                &BTreeMap::from([(
                    101,
                    CommissionRun {
                        finish_time: 200,
                        ship_ids: vec![4, 5],
                        completed: false,
                        offered: false,
                    },
                )]),
            )
            .unwrap()
            .as_slice(),
        )
        .unwrap();
        assert_eq!(projected.collection_list[0].finish_time, 200);
        assert_eq!(projected.collection_list[0].ship_id_list, vec![4, 5]);
    }

    #[test]
    fn completed_commission_is_removed_from_login_projection() {
        let source = Sc13002 {
            max_team: 2,
            collection_list: vec![proto::Collectioninfo {
                id: 101,
                finish_time: 100,
                over_time: 0,
                ship_id_list: vec![4],
            }],
        };
        let runs = BTreeMap::from([(
            101,
            CommissionRun {
                finish_time: 0,
                ship_ids: Vec::new(),
                completed: true,
                offered: false,
            },
        )]);
        let projected =
            Sc13002::decode(project(&source.encode_to_vec(), &runs).unwrap().as_slice()).unwrap();
        assert!(projected.collection_list.is_empty());
    }

    #[test]
    fn reward_ranges_choose_the_documented_lower_endpoint() {
        let row = serde_json::json!({"drop_display":[
            {"id":12,"type":2,"nums":"3~7"},
            {"id":59000,"type":2,"nums":"40"}
        ]});
        let drops = reward_entries(&row, &BTreeMap::new());
        assert_eq!(drops.len(), 1);
        assert_eq!(drops[0].number, 3);
    }
    #[test]
    fn generated_commission_is_projected_and_can_be_selected() {
        let templates = BTreeMap::from([
            (101, serde_json::json!({"type":4,"lv":1,"time":0})),
            (102, serde_json::json!({"type":4,"lv":1,"time":0})),
            (103, serde_json::json!({"type":4,"lv":99,"time":0})),
        ]);
        let source = Sc13002 {
            max_team: 2,
            collection_list: vec![],
        };
        assert_eq!(
            next_commission(&templates, &templates[&101], 101, 1, &source, 0, 4),
            Some(102)
        );
        let runs = BTreeMap::from([(
            102,
            CommissionRun {
                finish_time: 0,
                ship_ids: vec![],
                completed: false,
                offered: true,
            },
        )]);
        let projected =
            Sc13002::decode(project(&source.encode_to_vec(), &runs).unwrap().as_slice()).unwrap();
        assert_eq!(projected.collection_list[0].id, 102);
        assert_eq!(
            next_commission(&templates, &templates[&101], 101, 1, &projected, 0, 4),
            None
        );
    }
    #[test]
    fn daily_offer_switches_to_extra_after_ten() {
        let templates = BTreeMap::from([
            (101, serde_json::json!({"type":4,"lv":1,"time":0})),
            (102, serde_json::json!({"type":4,"lv":1,"time":0})),
            (103, serde_json::json!({"type":1,"lv":1,"time":0})),
        ]);
        let source = Sc13002 {
            max_team: 2,
            collection_list: vec![],
        };
        assert_eq!(
            next_commission(&templates, &templates[&101], 101, 1, &source, 0, 9),
            Some(102)
        );
        assert_eq!(
            next_commission(&templates, &templates[&101], 101, 1, &source, 0, 10),
            Some(103)
        );
    }
}
