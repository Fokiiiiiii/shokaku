use super::battle_packets::{daily_reward_seed, scenario_ship_exp, spend_oil};
use crate::{
    inventory::ledger::{Cost, Drop, DropKind, Inventory},
    login::{roster::Roster, snapshot::normalize_snapshot_ship},
    network::router::{Commander, Ctx},
    player::{
        document::{MeowfficerState, PlayerDocument},
        gamedata::GameData,
    },
    proto::{
        Activityinfo, CommanderExp, Cs40001, Cs40003, Dropinfo, Sc11200, Sc25001, Sc40002, Sc40004,
        ShipExp, Shipinfo,
    },
};
use prost::Message;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use shokaku_core::wire::WireMessage;
use std::collections::{BTreeMap, BTreeSet};

pub(super) const SYSTEM: u32 = 9;
const VICTORY_GOLD: u32 = 44;

#[derive(Clone, Default, Serialize, Deserialize)]
pub(crate) struct Progress {
    exp: u32,
    attempts: u32,
    wins: u32,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) cleared: BTreeMap<u32, BTreeSet<u32>>,
}

impl Progress {
    pub(crate) fn counters(&self) -> (u32, u32, u32) {
        (self.exp, self.attempts, self.wins)
    }
    pub(super) fn is_empty(&self) -> bool {
        self.attempts == 0
    }

    pub(crate) fn project(
        &self,
        payload: &[u8],
        data: Option<&GameData>,
        world_exp: u32,
    ) -> Option<Vec<u8>> {
        if self.is_empty() && world_exp == 0 {
            return Some(payload.to_vec());
        }
        let mut wire = WireMessage::parse(payload)?;
        let mut level = u32::try_from(wire.last_varint(3)?).ok()?;
        let mut exp = wire
            .last_varint(4)
            .unwrap_or(0)
            .saturating_add(u64::from(self.exp) + u64::from(world_exp));
        while let Some(needed) = data
            .and_then(|data| data.user_level_exp(level))
            .filter(|&needed| needed <= exp)
        {
            exp -= needed;
            level += 1;
        }
        wire.set_varint(3, u64::from(level));
        wire.set_varint(4, exp.min(u64::from(u32::MAX)));
        for (tag, count) in [(6, self.attempts), (7, self.wins)] {
            let base = wire.last_varint(tag).unwrap_or(0);
            wire.set_varint(tag, (base + u64::from(count)).min(u64::from(u32::MAX)));
        }
        Some(wire.encode())
    }

    pub(crate) fn project_activities(&self, activities: &mut Sc11200) {
        for activity in &mut activities.activity_list {
            if let Some(cleared) = self.cleared.get(&activity.id) {
                for &stage in cleared {
                    if !activity.data1_list.contains(&stage) {
                        activity.data1_list.push(stage);
                    }
                }
            }
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Battle {
    stage: u32,
    ships: Vec<u32>,
    flagship: Option<u32>,
    key: u32,
    end_oil: u64,
    sub_oil_cap: u64,
}

fn fleet_id(activity: &Activityinfo, ships: &[u32]) -> Option<u32> {
    let ships: BTreeSet<_> = ships.iter().copied().collect();
    activity
        .group_list
        .iter()
        .find(|fleet| {
            ships
                == fleet
                    .ship_list
                    .iter()
                    .copied()
                    .filter(|&id| id != 0)
                    .collect()
        })
        .map(|fleet| fleet.id)
}

fn activity_fleet_id(doc: &PlayerDocument, activity: &Activityinfo, ships: &[u32]) -> Option<u32> {
    if let Some(bytes) = doc
        .activity_permanent
        .as_ref()
        .and_then(|state| state.fleets.get(&activity.id))
    {
        return Activityinfo::decode(bytes.as_slice())
            .ok()
            .and_then(|saved| fleet_id(&saved, ships));
    }
    fleet_id(activity, ships)
}

pub(super) fn add_commander_exp(
    state: &mut MeowfficerState,
    ids: &[u32],
    gained: u32,
    mut rarity: impl FnMut(u32) -> Option<u32>,
) -> Vec<CommanderExp> {
    let mut seen = BTreeSet::new();
    ids.iter()
        .filter(|id| seen.insert(**id))
        .filter_map(|&id| {
            let cat = state.commanders.get_mut(&id)?;
            let rarity = rarity(cat.template_id)?;
            let (level, exp) = crate::meowfficer::upgrade::add_exp(cat, rarity, gained);
            cat.level = level;
            cat.exp = exp;
            Some(CommanderExp {
                commander_id: id,
                exp: gained,
            })
        })
        .collect()
}

fn has_stage(row: &Value, stage: u32) -> bool {
    let stage = u64::from(stage);
    row["ex_expedition"].as_u64() == Some(stage)
        || row["normal_expedition"]
            .as_array()
            .is_some_and(|rows| rows.iter().any(|id| id.as_u64() == Some(stage)))
        || row["ex_expedition_enemy"]
            .as_array()
            .is_some_and(|rows| rows.iter().any(|entry| entry[0].as_u64() == Some(stage)))
}

fn rewards(
    data: &GameData,
    display: Option<&Value>,
    config: &Value,
    request: &Cs40003,
) -> Vec<Dropinfo> {
    let mut drops = Vec::new();
    if let Some(entries) = display.and_then(Value::as_array) {
        for entry in entries {
            let Some(kind) = entry[0]
                .as_u64()
                .and_then(|value| u32::try_from(value).ok())
            else {
                continue;
            };
            let Some(id) = entry[1]
                .as_u64()
                .and_then(|value| u32::try_from(value).ok())
            else {
                continue;
            };
            let count = entry[2]
                .as_u64()
                .and_then(|value| u32::try_from(value).ok());
            let (r#type, id, number) = match (kind, id, count) {
                (2, 59001, count) => (1, 1, count.unwrap_or(VICTORY_GOLD)),
                (1, 1, Some(count)) => (1, 1, count),
                (2, id, Some(count)) if data.item(id).is_some() => (2, id, count),
                _ => continue,
            };
            if number != 0 {
                drops.push(Dropinfo { r#type, id, number });
            }
        }
    }
    let (damage, hp) = request
        .enemy_info
        .iter()
        .fold((0u64, 0u64), |(damage, hp), enemy| {
            (
                damage + u64::from(enemy.damage_taken.min(enemy.total_hp)),
                hp + u64::from(enemy.total_hp),
            )
        });
    if let Some(id) = config["damage_resource"]
        .as_u64()
        .and_then(|value| u32::try_from(value).ok())
        && id != 0
        && damage > 0
    {
        drops.push(Dropinfo {
            r#type: 1,
            id,
            number: (damage * 100).div_ceil(hp) as u32,
        });
    }
    drops
}

fn event_config<'a>(ctx: &Ctx<'a>, stage: u32) -> Option<(&'a Value, Option<Activityinfo>)> {
    let data = ctx.gamedata?;
    let health_boss = |id| data.world_config("activity_event_worldboss", id);
    let active = ctx
        .snapshot?
        .payload(11200)
        .and_then(|bytes| Sc11200::decode(bytes).ok());
    active
        .into_iter()
        .flat_map(|page| page.activity_list)
        .filter_map(|activity| {
            let row = data.world_config("activity_template", activity.id)?;
            if row["type"].as_u64() != Some(52) {
                return None;
            }
            let config_id = row["config_id"].as_u64()?.try_into().ok()?;
            Some((health_boss(config_id)?, Some(activity)))
        })
        .find(|(row, _)| has_stage(row, stage))
        .or_else(|| {
            data.world_configs("activity_event_worldboss")
                .map(|(_, row)| row)
                .find(|row| has_stage(row, stage))
                .map(|row| (row, None))
        })
}

pub(super) fn ship_state(
    doc: &PlayerDocument,
    roster: &Roster<'_>,
    id: u32,
) -> Option<(Shipinfo, WireMessage)> {
    if !roster.owned_ids().contains(&id) {
        return None;
    }
    let bytes = doc
        .trained_ship(id)
        .or_else(|| normalize_snapshot_ship(&roster.ship_bytes(id)?))?;
    Some((
        Shipinfo::decode(bytes.as_slice()).ok()?,
        WireMessage::parse(&bytes)?,
    ))
}

pub(super) fn is_submarine(data: &GameData, ship: &Shipinfo) -> bool {
    data.ship_statistics(ship.template_id)
        .is_some_and(|row| matches!(row.kind, Some(8 | 17 | 22)))
}

fn end_oil(data: &GameData, ship: &Shipinfo) -> Option<u64> {
    let base = data
        .ship_template(ship.template_id)?
        .oil_at_end
        .unwrap_or(0);
    let ratio = data
        .ship_level(ship.level)
        .and_then(|row| row.fight_oil_ratio)
        .unwrap_or(10_000);
    Some(u64::from(base) * u64::from(ratio) / 10_000)
}

fn inventory(ctx: &Ctx<'_>) -> Option<Inventory> {
    let snapshot = ctx.snapshot?;
    Inventory::starting(snapshot)
}

pub(super) fn begin(ctx: &Ctx<'_>, commander: Commander, request: Cs40001) -> Sc40002 {
    let result = (|| {
        let data = ctx.gamedata?;
        let stage = request.data;
        data.expedition(stage)?;
        let (config, activity) = event_config(ctx, stage)?;
        let inventory = inventory(ctx)?;
        let snapshot = ctx.snapshot?;
        let ships = request.ship_id_list;
        let ship_set: BTreeSet<_> = ships.iter().collect();
        if ships.is_empty() || ships.len() > 6 || ship_set.len() != ships.len() {
            return None;
        }
        let result = ctx.player_state?.write(Some(commander.0), |doc| {
            if let Some(battle) = doc
                .battle_packets
                .as_ref()
                .and_then(|state| state.cooperative_started.as_ref())
                && battle.stage == stage
                && battle.ships == ships
            {
                return Ok(battle.key);
            }
            crate::ship::morale::recover(ctx, doc);
            let roster = Roster::new(snapshot, ctx.grant, doc);
            let mut start_oil = 0;
            let mut end = 0;
            let mut flagship = None;
            let morale = data.gameset_number("battle_consume_energy").unwrap_or(2);
            let mut updates = Vec::new();
            for &id in &ships {
                let (ship, mut wire) = ship_state(doc, &roster, id).ok_or(())?;
                let template = data.ship_template(ship.template_id).ok_or(())?;
                if !is_submarine(data, &ship) {
                    start_oil += u64::from(template.oil_at_start.unwrap_or(0));
                }
                if data
                    .ship_statistics(ship.template_id)
                    .is_some_and(|row| matches!(row.kind, Some(4 | 5 | 6 | 7 | 10 | 12 | 13)))
                {
                    flagship.get_or_insert(id);
                }
                end += end_oil(data, &ship).ok_or(())?;
                wire.set_varint(6, u64::from(ship.energy.saturating_sub(morale)));
                updates.push((id, wire.encode()));
            }
            let capped = activity.as_ref().is_some_and(|activity| {
                activity.data1_list.contains(&stage)
                    || doc.battle_packets.as_ref().is_some_and(|state| {
                        state
                            .cooperative_progress
                            .cleared
                            .get(&activity.id)
                            .is_some_and(|stages| stages.contains(&stage))
                    })
            });
            let fleet = activity
                .as_ref()
                .and_then(|activity| activity_fleet_id(doc, activity, &ships))
                .or_else(|| {
                    let activity = activity.as_ref()?;
                    let saved = doc
                        .activity_permanent
                        .as_ref()?
                        .fleets
                        .contains_key(&activity.id);
                    (!saved).then_some(1)
                });
            if capped && fleet.is_none() {
                return Err(());
            }
            let fleet = fleet.unwrap_or(1).max(1) as usize;
            let cap = if capped {
                &config["use_oil_limit"][fleet - 1]
            } else {
                &Value::Null
            };
            let main_cap = cap[0].as_u64().unwrap_or(0);
            if main_cap > 0 {
                end = end.min(main_cap.saturating_sub(start_oil));
            }
            let ledger = doc.inventory.clone().unwrap_or_default();
            if inventory.effective(&ledger).balance(DropKind::Resource, 2) < start_oil + end {
                return Err(());
            }
            let mut ledger = spend_oil(&inventory, &ledger, start_oil).map_err(|_| ())?;
            let ticket = config["ticket"].as_u64().unwrap_or(0) as u32;
            if ticket != 0 {
                ledger = inventory
                    .spend(
                        &ledger,
                        &[Cost {
                            kind: DropKind::Resource,
                            id: ticket,
                            count: 1,
                        }],
                    )
                    .map_err(|_| ())?;
            }
            let key = daily_reward_seed() % 9_999 + 1;
            doc.inventory = Some(ledger);
            doc.academy
                .get_or_insert_with(Default::default)
                .ship_updates
                .extend(updates);
            doc.battle_packets
                .get_or_insert_with(Default::default)
                .cooperative_started = Some(Battle {
                stage,
                ships,
                flagship,
                key,
                end_oil: end,
                sub_oil_cap: cap[1].as_u64().unwrap_or(0),
            });
            Ok::<_, ()>(key)
        })?;
        result.ok()
    })();
    Sc40002 {
        result: u32::from(result.is_none()),
        key: result,
        drop_performance: Vec::new(),
    }
}

pub(super) fn finish(ctx: &Ctx<'_>, commander: Commander, request: Cs40003) -> Sc40004 {
    (|| {
        let data = ctx.gamedata?;
        let expedition = data.expedition(request.data)?;
        let (config, activity) = event_config(ctx, request.data)?;
        let snapshot = ctx.snapshot?;
        let inventory = inventory(ctx)?;
        ctx.player_state?
            .write(Some(commander.0), |doc| {
                let state = doc.battle_packets.as_ref().ok_or(())?;
                let battle = state.cooperative_started.as_ref().ok_or(())?;
                if battle.stage != request.data {
                    return Err(());
                }
                let score = request.score.unwrap_or_default();
                let won = score > 1;
                if score > 4 || request.statistics.len() > battle.ships.len() + 3 {
                    return Err(());
                }
                let base_exp = expedition.exp.unwrap_or(0) as u32;
                let roster = Roster::new(snapshot, ctx.grant, doc);
                let mvp = request
                    .statistics
                    .iter()
                    .max_by_key(|stat| stat.damage_cause)
                    .map_or(0, |stat| stat.ship_id);
                let mut seen = BTreeSet::new();
                let mut updates = Vec::new();
                let mut ship_exp_list = Vec::new();
                let mut submarine_oil = 0;
                for stat in &request.statistics {
                    let id = stat.ship_id;
                    if !seen.insert(id) {
                        return Err(());
                    }
                    let (mut ship, mut wire) = ship_state(doc, &roster, id).ok_or(())?;
                    if !battle.ships.contains(&id) {
                        if !is_submarine(data, &ship) {
                            return Err(());
                        }
                        submarine_oil += end_oil(data, &ship).ok_or(())?;
                    }
                    let exp = scenario_ship_exp(
                        base_exp,
                        score,
                        ship.energy,
                        battle.flagship == Some(id),
                        mvp == id,
                    );
                    crate::fleet::naval_academy::add_ship_exp(&mut ship, exp, data).ok_or(())?;
                    wire.set_varint(3, u64::from(ship.level));
                    wire.set_varint(4, u64::from(ship.exp));
                    updates.push((id, wire.encode()));
                    ship_exp_list.push(ShipExp {
                        ship_id: id,
                        exp,
                        intimacy: 10_000,
                        energy: 0,
                    });
                }
                if won && !battle.ships.iter().any(|id| seen.contains(id)) {
                    return Err(());
                }
                let ledger = doc.inventory.clone().unwrap_or_default();
                let (drop_info, ledger) = if won {
                    if battle.sub_oil_cap > 0 {
                        submarine_oil = submarine_oil.min(battle.sub_oil_cap);
                    }
                    let ledger = spend_oil(&inventory, &ledger, battle.end_oil + submarine_oil)
                        .map_err(|_| ())?;
                    let rewards =
                        rewards(data, expedition.award_display.as_ref(), config, &request);
                    let drops = rewards
                        .iter()
                        .map(|drop| Drop {
                            kind: DropKind::from_lua(drop.r#type),
                            id: drop.id,
                            count: u64::from(drop.number),
                        })
                        .collect::<Vec<_>>();
                    (rewards, inventory.grant(&ledger, &drops).map_err(|_| ())?)
                } else {
                    (Vec::new(), ledger)
                };
                doc.inventory = Some(ledger);
                doc.academy
                    .get_or_insert_with(Default::default)
                    .ship_updates
                    .extend(updates);
                let gained = expedition
                    .exp_commander
                    .and_then(|value| u32::try_from(value).ok())
                    .unwrap_or(0);
                let commander_exp = if gained > 0 && !request.commander_id_list.is_empty() {
                    if doc.meowfficer.is_none()
                        && let Some(message) = snapshot
                            .payload(25001)
                            .and_then(|bytes| Sc25001::decode(bytes).ok())
                    {
                        doc.meowfficer = Some(crate::meowfficer::build::initial_state(message));
                    }
                    doc.meowfficer.as_mut().map_or_else(Vec::new, |state| {
                        add_commander_exp(state, &request.commander_id_list, gained, |template| {
                            data.commander_templates()
                                .find(|row| row.id == template)
                                .map(|row| row.rarity)
                        })
                    })
                } else {
                    Vec::new()
                };
                let state = doc.battle_packets.as_mut().ok_or(())?;
                state.cooperative_started = None;
                let player_exp = if won {
                    super::battle_packets::COMMANDER_EXP_S
                } else {
                    0
                };
                let progress = &mut state.cooperative_progress;
                progress.exp = progress.exp.saturating_add(player_exp);
                progress.attempts = progress.attempts.saturating_add(1);
                progress.wins = progress.wins.saturating_add(u32::from(won));
                if let Some(activity) = activity {
                    progress
                        .cleared
                        .entry(activity.id)
                        .or_default()
                        .insert(request.data);
                }
                crate::ship::affection::award(
                    ctx,
                    doc,
                    crate::ship::morale::battle_cost(data, SYSTEM),
                    score,
                    mvp,
                    &mut ship_exp_list,
                );
                if won {
                    crate::ship::phantom::record_victories(doc, seen);
                }
                Ok::<_, ()>(Sc40004 {
                    result: 0,
                    drop_info,
                    player_exp,
                    ship_exp_list,
                    commander_exp,
                    mvp,
                    ..Default::default()
                })
            })?
            .ok()
    })()
    .unwrap_or_else(|| Sc40004 {
        result: 1,
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selected_fleet_prefers_saved_activity_formation() {
        let snapshot = Activityinfo {
            id: 2059003,
            group_list: vec![crate::proto::Groupinfo {
                id: 1,
                ship_list: vec![11, 12],
                ..Default::default()
            }],
            ..Default::default()
        };
        let saved = Activityinfo {
            id: 2059003,
            group_list: vec![crate::proto::Groupinfo {
                id: 3,
                ship_list: vec![21, 22],
                ..Default::default()
            }],
            ..Default::default()
        };
        let doc = PlayerDocument {
            activity_permanent: Some(crate::activity::permanent::PermanentState {
                fleets: BTreeMap::from([(saved.id, saved.encode_to_vec())]),
                ..Default::default()
            }),
            ..Default::default()
        };

        assert_eq!(activity_fleet_id(&doc, &snapshot, &[21, 22]), Some(3));
        assert_eq!(activity_fleet_id(&doc, &snapshot, &[11, 12]), None);
    }

    #[test]
    fn commander_experience_updates_only_selected_owned_commanders() {
        let mut state = MeowfficerState {
            commanders: BTreeMap::from([
                (
                    9,
                    crate::player::document::Meowfficer {
                        template_id: 1001,
                        level: 1,
                        exp: 98,
                        ..Default::default()
                    },
                ),
                (
                    10,
                    crate::player::document::Meowfficer {
                        template_id: 1002,
                        level: 1,
                        exp: 0,
                        ..Default::default()
                    },
                ),
            ]),
            ..Default::default()
        };

        let awarded = add_commander_exp(&mut state, &[9, 9, 404], 5, |template| {
            (template == 1001).then_some(3)
        });

        assert_eq!(
            awarded,
            vec![CommanderExp {
                commander_id: 9,
                exp: 5
            }]
        );
        assert_eq!(state.commanders[&9].level, 2);
        assert_eq!(state.commanders[&9].exp, 3);
        assert_eq!(state.commanders[&10].exp, 0);
    }
}
