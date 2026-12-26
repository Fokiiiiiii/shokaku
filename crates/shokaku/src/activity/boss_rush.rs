use crate::{
    inventory::ledger::{Cost, DropKind, Inventory},
    login::roster::Roster,
    network::router::{Commander, Ctx},
    proto::*,
};
use prost::Message;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;

pub(super) const TYPE: u32 = 93;
const SYSTEM: u32 = 12;
const SYSTEM_EXTRA: u32 = 13;
const COLLAB_BOSS_RUSH_TYPE: u64 = 132;
const FULL_BOSS_HP: u32 = 10_000;

fn number(row: &Value, key: &str) -> u64 {
    row.get(key).and_then(Value::as_u64).unwrap_or(0)
}

fn values(value: &Value, output: &mut Vec<u32>) {
    match value {
        Value::Array(items) => items.iter().for_each(|item| values(item, output)),
        Value::Number(value) => {
            if let Some(value) = value.as_u64().and_then(|value| u32::try_from(value).ok()) {
                output.push(value);
            }
        }
        _ => {}
    }
}

fn is_open(ctx: &Ctx<'_>, act_id: u32) -> bool {
    let Some(snapshot) = ctx.snapshot else {
        return false;
    };
    let Some(payload) = snapshot.payload(11200) else {
        return false;
    };
    let Ok(activity_list) = Sc11200::decode(payload) else {
        return false;
    };
    activity_list
        .activity_list
        .iter()
        .any(|activity| activity.id == act_id && activity.stop_time > ctx.clock.unix_seconds())
}

pub fn data(ctx: &Ctx<'_>, _commander: Commander, req: Cs26081) -> Option<Sc26082> {
    let activity = ctx
        .gamedata
        .and_then(|data| data.world_config("activity_template", req.act_id));
    if !is_open(ctx, req.act_id)
        || activity.is_none_or(|row| number(row, "type") != COLLAB_BOSS_RUSH_TYPE)
    {
        return Some(Sc26082 {
            result: 1,
            boss_list: Vec::new(),
        });
    }
    let mut series_ids = Vec::new();
    if let Some(config) = activity.and_then(|row| row.get("config_data")) {
        values(config, &mut series_ids);
    }
    series_ids.sort_unstable();
    series_ids.dedup();
    let boss_list = series_ids
        .into_iter()
        .filter_map(|series_id| {
            let data = ctx.gamedata?;
            let series = data.world_config("extraenemy_series_template", series_id)?;
            let mut boss_ids = Vec::new();
            if let Some(bosses) = series.get("boss_id") {
                values(bosses, &mut boss_ids);
            }
            boss_ids.first().copied().map(|id| Boss4th {
                id,
                boss_hp: FULL_BOSS_HP,
                death: 0,
                hour_traffic: 0,
                hour_off: 0,
            })
        })
        .collect();
    Some(Sc26082 {
        result: 0,
        boss_list,
    })
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Run {
    stop: u32,
    system: u32,
    stages: Vec<u32>,
    fleets: Vec<Vec<u32>>,
    oil: Vec<(u64, u64)>,
    index: usize,
    key: Option<u32>,
}

fn ids(value: &Value) -> Option<Vec<u32>> {
    value
        .as_array()?
        .iter()
        .map(super::operations::number)
        .collect()
}

fn stop_time(template: &Value, region: &str, now: u32) -> Option<u32> {
    let time = template.get("time")?;
    if time.get(0)?.as_str()? != "timer" {
        return None;
    }
    let start = super::permanent::timer_timestamp(time.get(1)?, region)?;
    let end = super::permanent::timer_timestamp(time.get(2)?, region)?;
    (start <= now && now < end).then_some(end)
}

fn consume(
    base: &Inventory,
    doc: &mut crate::player::document::PlayerDocument,
    count: u64,
) -> Result<(), ()> {
    if count != 0 {
        doc.inventory = Some(
            base.spend(
                &doc.inventory.clone().unwrap_or_default(),
                &[Cost {
                    kind: DropKind::Resource,
                    id: 2,
                    count,
                }],
            )
            .map_err(|_| ())?,
        );
    }
    Ok(())
}

fn fleet_cost(
    data: &crate::player::gamedata::GameData,
    roster: &Roster<'_>,
    ships: &[u32],
) -> Option<(u64, u64)> {
    let mut start = 0;
    let mut end = 0;
    for &id in ships {
        let ship = roster.effective_ship(id)?;
        let template = data.ship_template(ship.template_id)?;
        let ratio = data
            .ship_level(ship.level)
            .and_then(|row| row.fight_oil_ratio)
            .unwrap_or(10_000);
        start += u64::from(template.oil_at_start.unwrap_or(0));
        end += u64::from(template.oil_at_end.unwrap_or(0)) * u64::from(ratio) / 10_000;
    }
    Some((start, end))
}

pub(super) fn trace(
    ctx: &Ctx<'_>,
    commander: Commander,
    req: Cs11202,
    template: &Value,
) -> Option<Sc11203> {
    let failed = Sc11203 {
        result: 1,
        ..Default::default()
    };
    let Some(series) = req
        .arg1
        .filter(|id| ids(&template["config_data"]).is_some_and(|series| series.contains(id)))
    else {
        return Some(failed);
    };
    if req.cmd != 1 {
        return Some(failed);
    }
    let data = ctx.gamedata?;
    let snapshot = ctx.snapshot?;
    let Some(row) = data.world_config("activity_series_enemy", series) else {
        return Some(failed);
    };
    let Some(stages) = ids(&row["expedition_id"]).filter(|stages| (1..=10).contains(&stages.len()))
    else {
        return Some(failed);
    };
    let system = if number(row, "type") == 3 {
        SYSTEM_EXTRA
    } else {
        SYSTEM
    };
    let mode = req
        .arg2
        .unwrap_or(if req.arg_list.len() == 1 { 1 } else { 2 });
    let first_fleet = series.checked_mul(10)?;
    let sub_id = first_fleet.checked_add(stages.len() as u32)?;
    if !matches!(mode, 1 | 2)
        || req.arg_list.is_empty()
        || req.arg_list.len() > stages.len()
        || req
            .arg_list
            .iter()
            .any(|id| !(first_fleet..sub_id).contains(id))
        || (mode == 1 && req.arg_list.as_slice() != [first_fleet])
        || (!req.arg_list2.is_empty() && req.arg_list2.as_slice() != [sub_id])
    {
        return Some(failed);
    }
    let login_info = snapshot
        .payload(11200)
        .and_then(|input| Sc11200::decode(input).ok())
        .and_then(|packet| {
            packet
                .activity_list
                .into_iter()
                .find(|info| info.id == req.activity_id)
        });
    let inventory = super::operations::snapshot_inventory(ctx)?;
    let now = ctx.clock.unix_seconds();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let empty = super::permanent::PermanentState::default();
        let permanent = doc.activity_permanent.as_ref().unwrap_or(&empty);
        let info = permanent
            .active_operation(req.activity_id, now, || {
                login_info.or_else(|| {
                    stop_time(template, &doc.region, now).map(|stop_time| Activityinfo {
                        id: req.activity_id,
                        stop_time,
                        ..Default::default()
                    })
                })
            })
            .ok_or(())?;
        let saved = permanent
            .fleets
            .get(&req.activity_id)
            .and_then(|bytes| Activityinfo::decode(bytes.as_slice()).ok());
        let groups = saved
            .as_ref()
            .map_or(&info.group_list, |saved| &saved.group_list);
        let roster = Roster::new(snapshot, ctx.grant, doc);
        let fleet = |id| {
            groups
                .iter()
                .find(|group| group.id == id)
                .map(|group| {
                    group
                        .ship_list
                        .iter()
                        .copied()
                        .filter(|id| *id != 0)
                        .collect::<Vec<_>>()
                })
                .filter(|ships| {
                    !ships.is_empty() && ships.iter().all(|id| roster.owned_ids().contains(id))
                })
        };
        let sub = req
            .arg_list2
            .first()
            .map(|&id| fleet(id).ok_or(()))
            .transpose()?
            .unwrap_or_default();
        let mut fleets = Vec::with_capacity(stages.len());
        let mut oil = Vec::with_capacity(stages.len());
        let caps = ids(&row["use_oil_limit"]).unwrap_or_default();
        let cap = |value: u64, i: usize| {
            caps.get(i)
                .filter(|&&max| max > 0)
                .map_or(value, |&max| value.min(u64::from(max)))
        };
        for index in 0..stages.len() {
            let ships =
                fleet(req.arg_list.get(index).copied().unwrap_or(req.arg_list[0])).ok_or(())?;
            let (start, end) = if system == SYSTEM {
                fleet_cost(data, &roster, &ships).ok_or(())?
            } else {
                (0, 0)
            };
            let end = cap(start + end, 0).saturating_sub(start);
            fleets.push(ships);
            oil.push((start, end));
        }
        let sub_cost = if system == SYSTEM {
            cap(fleet_cost(data, &roster, &sub).ok_or(())?.1, 1)
        } else {
            0
        };
        let entry = number(row, "oil");
        let total = entry
            + oil
                .iter()
                .map(|&(start, end)| start + end + sub_cost)
                .sum::<u64>();
        if inventory
            .effective(&doc.inventory.clone().unwrap_or_default())
            .balance(DropKind::Resource, 2)
            < total
        {
            return Err(());
        }
        consume(&inventory, doc, entry)?;
        doc.activity_permanent
            .get_or_insert_with(Default::default)
            .boss_rush = Some(Run {
            stop: info.stop_time,
            system,
            stages,
            fleets,
            oil,
            index: 0,
            key: None,
        });
        Ok::<_, ()>(())
    })?;
    Some(if result.is_ok() {
        Sc11203::default()
    } else {
        failed
    })
}

pub(crate) fn is_system(system: u32) -> bool {
    matches!(system, SYSTEM | SYSTEM_EXTRA)
}

fn run(
    ctx: &Ctx<'_>,
    doc: &crate::player::document::PlayerDocument,
    system: u32,
    stage: u32,
) -> Option<Run> {
    let run = doc.activity_permanent.as_ref()?.boss_rush.as_ref()?;
    (run.system == system
        && (run.stop == 0 || ctx.clock.unix_seconds() < run.stop)
        && run.stages.get(run.index) == Some(&stage))
    .then(|| run.clone())
}

pub(crate) fn begin(ctx: &Ctx<'_>, commander: Commander, req: Cs40001) -> Option<Sc40002> {
    use crate::operations::challenge2_packets::{battle_response, new_battle_key};
    let base = super::operations::snapshot_inventory(ctx)?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut run = run(ctx, doc, req.system, req.data).ok_or(())?;
        let fleet = run.fleets.get(run.index).ok_or(())?;
        let supplied = req.ship_id_list.iter().copied().collect::<BTreeSet<_>>();
        if supplied.len() != req.ship_id_list.len() || supplied != fleet.iter().copied().collect() {
            return Err(());
        }
        if let Some(key) = run.key {
            return Ok(key);
        }
        let key = new_battle_key().ok_or(())?;
        let (start, end) = *run.oil.get(run.index).ok_or(())?;
        if base
            .effective(&doc.inventory.clone().unwrap_or_default())
            .balance(DropKind::Resource, 2)
            < start + end
        {
            return Err(());
        }
        consume(&base, doc, start)?;
        run.key = Some(key);
        if let Some(data) = ctx.gamedata {
            let cost = crate::ship::morale::battle_cost(data, req.system);
            crate::ship::morale::consume(ctx, doc, &req.ship_id_list, cost);
        }
        doc.activity_permanent.as_mut().ok_or(())?.boss_rush = Some(run);
        Ok(key)
    })?;
    Some(battle_response(result.ok()))
}

pub(crate) fn finish(ctx: &Ctx<'_>, commander: Commander, req: Cs40003) -> Option<Sc40004> {
    let base = super::operations::snapshot_inventory(ctx)?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut run = run(ctx, doc, req.system, req.data).ok_or(())?;
        run.key.take().ok_or(())?;
        if req.score.unwrap_or_default() > 1 {
            let (_, end) = *run.oil.get(run.index).ok_or(())?;
            consume(&base, doc, end)?;
            run.index += 1;
        }
        doc.activity_permanent.as_mut().ok_or(())?.boss_rush = Some(run);
        let cost = ctx
            .gamedata
            .map_or(0, |data| crate::ship::morale::battle_cost(data, req.system));
        if cost == 0 {
            return Ok((0, Vec::new()));
        }
        let mvp = crate::ship::affection::mvp(&req);
        let mut ship_exp_list = crate::ship::affection::result_rows(doc, &req);
        crate::ship::affection::award(
            ctx,
            doc,
            cost,
            req.score.unwrap_or_default(),
            mvp,
            &mut ship_exp_list,
        );
        Ok::<_, ()>((mvp, ship_exp_list))
    })?;
    Some(match result {
        Ok((mvp, ship_exp_list)) => Sc40004 {
            mvp,
            ship_exp_list,
            ..Default::default()
        },
        Err(_) => Sc40004 {
            result: 1,
            ..Default::default()
        },
    })
}
