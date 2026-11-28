use crate::{
    network::router::{Commander, Ctx, Router},
    packet::Packet,
    proto::*,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

const ACTIVITY_TYPE: u32 = 129;
const INITIAL_PT: u64 = 1_000;

#[derive(Clone, Default, Deserialize, Serialize)]
pub struct CityRebuildState {
    #[serde(default)]
    cities: BTreeMap<u32, City>,
}

#[derive(Clone, Default, Deserialize, Serialize)]
struct City {
    pt: u64,
    summary_pt: u64,
    max_level: u32,
    awarded_level: u32,
    city_level: u32,
    cur_level: u32,
    max_display: u32,
    fight_time: u32,
    left_hp: u64,
    #[serde(default)]
    units: BTreeMap<u32, Unit>,
    #[serde(default)]
    buffs: BTreeMap<u32, u32>,
}

#[derive(Clone, Default, Deserialize, Serialize)]
struct Unit {
    start_time: u32,
    done: bool,
}

impl CityRebuildState {
    pub fn valid(&self) -> bool {
        self.cities.len() <= 256
            && self.cities.iter().all(|(id, city)| {
                *id > 0
                    && city.units.len() <= 4096
                    && city.buffs.len() <= 32
                    && city.units.keys().all(|id| *id > 0)
                    && city
                        .buffs
                        .iter()
                        .all(|(group, level)| *group > 0 && *level > 0)
            })
    }
}

pub struct GetData;
impl Packet for GetData {
    const REQUEST: u16 = 26060;
    const RESPONSE: u16 = 26061;
    type Request = Cs26060;
    type Response = Sc26061;
}

pub struct Recruited;
impl Packet for Recruited {
    const REQUEST: u16 = 26062;
    const RESPONSE: u16 = 26063;
    type Request = Cs26062;
    type Response = Sc26063;
}

pub struct Build;
impl Packet for Build {
    const REQUEST: u16 = 26064;
    const RESPONSE: u16 = 26065;
    type Request = Cs26064;
    type Response = Sc26065;
}

pub struct UpgradeBuff;
impl Packet for UpgradeBuff {
    const REQUEST: u16 = 26066;
    const RESPONSE: u16 = 26067;
    type Request = Cs26066;
    type Response = Sc26067;
}

pub struct Collect;
impl Packet for Collect {
    const REQUEST: u16 = 26068;
    const RESPONSE: u16 = 26069;
    type Request = Cs26068;
    type Response = Sc26069;
}

pub struct ChooseLevel;
impl Packet for ChooseLevel {
    const REQUEST: u16 = 26070;
    const RESPONSE: u16 = 26071;
    type Request = Cs26070;
    type Response = Sc26071;
}

pub struct StartFight;
impl Packet for StartFight {
    const REQUEST: u16 = 26072;
    const RESPONSE: u16 = 26073;
    type Request = Cs26072;
    type Response = Sc26073;
}

pub fn router(router: Router) -> Router {
    router
        .authed::<GetData, _>(get_data)
        .authed::<Recruited, _>(recruited)
        .authed::<Build, _>(build)
        .authed::<UpgradeBuff, _>(upgrade_buff)
        .authed::<Collect, _>(collect)
        .authed::<ChooseLevel, _>(choose_level)
        .authed::<StartFight, _>(start_fight)
}

fn number(row: &serde_json::Value, key: &str) -> u32 {
    row.get(key)
        .and_then(|v| v.as_u64().or_else(|| v.as_str()?.parse().ok()))
        .and_then(|v| u32::try_from(v).ok())
        .unwrap_or(0)
}

fn array(row: &serde_json::Value, key: &str) -> Vec<u32> {
    row.get(key)
        .and_then(serde_json::Value::as_array)
        .map(|values| {
            values
                .iter()
                .map(|value| {
                    value
                        .as_u64()
                        .and_then(|n| u32::try_from(n).ok())
                        .unwrap_or(0)
                })
                .collect()
        })
        .unwrap_or_default()
}

fn param(ctx: &Ctx<'_>, number: u32) -> f64 {
    let key = format!("ninja_Param{number}");
    let Some(value) = ctx.gamedata.and_then(|data| data.gameset(&key)) else {
        return 0.0;
    };
    if value.key_value != 0 {
        value.key_value as f64
    } else {
        value
            .description
            .as_ref()
            .and_then(serde_json::Value::as_str)
            .and_then(|value| value.parse().ok())
            .unwrap_or(0.0)
    }
}

fn rows<'a>(ctx: &'a Ctx<'_>, name: &str) -> Option<&'a BTreeMap<u32, serde_json::Value>> {
    ctx.gamedata?.city_rebuild_table(name)
}

fn open_activity(ctx: &Ctx<'_>, id: u32) -> bool {
    ctx.gamedata
        .and_then(|data| data.activity_template(id))
        .is_some_and(|row| number(row, "type") == ACTIVITY_TYPE)
}

fn city_mut(state: &mut CityRebuildState, id: u32) -> &mut City {
    state.cities.entry(id).or_insert_with(|| City {
        pt: INITIAL_PT,
        city_level: 1,
        cur_level: 1,
        left_hp: 0,
        ..City::default()
    })
}

fn update_level(city: &mut City, levels: &BTreeMap<u32, serde_json::Value>) {
    loop {
        let current = city.city_level.max(1);
        let Some(level) = levels.values().find(|row| number(row, "level") == current) else {
            break;
        };
        let includes = array(level, "include");
        if includes.is_empty()
            || !includes
                .iter()
                .all(|id| city.units.get(id).is_some_and(|unit| unit.done))
        {
            break;
        }
        city.city_level = current.saturating_add(1);
    }
}

fn ninja_pt(value: u64) -> NinjaPt {
    NinjaPt {
        b: (value / 1_000_000_000) as u32,
        m: ((value % 1_000_000_000) / 1_000_000) as u32,
        k: (value % 1_000_000) as u32,
    }
}

fn adjust(city: &City) -> NinjaAdjust {
    NinjaAdjust {
        time: city.fight_time,
        left_hp: ninja_pt(city.left_hp),
        max_level: city.max_level,
    }
}

fn can_choose_level(city: &City, level: u32, enemies: &BTreeMap<u32, serde_json::Value>) -> bool {
    enemies.contains_key(&level) && level <= city.max_level.saturating_add(1)
}

fn settle(ctx: &Ctx<'_>, city: &mut City, now: u32) {
    if city.fight_time == 0 || now <= city.fight_time {
        return;
    }
    let Some(enemies) = rows(ctx, "activity_ninja_enemy") else {
        city.fight_time = now;
        return;
    };
    let level = city.cur_level.max(1);
    let Some(enemy) = enemies.get(&level) else {
        city.fight_time = now;
        return;
    };
    let base = enemy
        .get("basic")
        .and_then(serde_json::Value::as_f64)
        .unwrap_or(1.0);
    let boss_multiplier = if level.is_multiple_of(5) {
        param(ctx, 10)
    } else {
        1.0
    };
    let hp_scale = if level < 51 {
        f64::from(level.saturating_sub(1)) + param(ctx, 9).powf(f64::from(level.saturating_sub(1)))
    } else {
        let p16 = param(ctx, 16);
        p16 + param(ctx, 9).powf(p16) * param(ctx, 13).powf(f64::from(level) - (p16 + 1.0))
    };
    let hp = (base
        * hp_scale
        * boss_multiplier
        * param(ctx, 11).powf(f64::from(
            city.buffs.get(&3).copied().unwrap_or(1).saturating_sub(1),
        )))
    .ceil()
    .max(1.0) as u64;
    let facility_count = city
        .units
        .iter()
        .filter(|(id, unit)| {
            unit.done
                && rows(ctx, "activity_ninja_building")
                    .and_then(|rows| rows.get(id))
                    .is_some_and(|row| number(row, "type") == 1)
        })
        .count() as u64;
    let troop_count = city
        .units
        .iter()
        .filter(|(id, unit)| {
            unit.done
                && rows(ctx, "activity_ninja_building")
                    .and_then(|rows| rows.get(id))
                    .is_some_and(|row| number(row, "type") == 2)
        })
        .count() as f64;
    let buff = |group: u32| f64::from(city.buffs.get(&group).copied().unwrap_or(1));
    let facility_dps = ((facility_count as f64 + buff(10))
        * (1.0 + param(ctx, 1).powf(buff(8) - 1.0) / param(ctx, 2).max(1.0))
        * param(ctx, 3).powf(buff(9) - 1.0)
        + param(ctx, 4) * buff(7))
    .ceil();
    let troop_dps = ((troop_count + buff(5)) * param(ctx, 5).powf(buff(1) - 1.0)
        + param(ctx, 6) * buff(2))
    .ceil();
    let dps = (facility_dps + troop_dps).max(1.0) as u64;
    let elapsed = u64::from(now - city.fight_time);
    let initial_hp = if city.left_hp == 0 { hp } else { city.left_hp };
    let first_kill = initial_hp.div_ceil(dps);
    if elapsed < first_kill {
        city.left_hp = initial_hp - elapsed * dps;
    } else {
        let each_kill = hp.div_ceil(dps).max(1);
        let kills = 1 + (elapsed - first_kill) / each_kill;
        city.summary_pt = city.summary_pt.saturating_add(
            kills.saturating_mul(
                (param(ctx, 14).powf(f64::from(level)) * param(ctx, 15).powf(buff(4)))
                    .ceil()
                    .max(1.0) as u64,
            ),
        );
        city.max_level = city.max_level.max(level);
        city.left_hp = hp.saturating_sub((elapsed - first_kill) % each_kill * dps);
    }
    city.fight_time = now;
}

fn collect(ctx: &Ctx<'_>, commander: Commander, req: Cs26068) -> Option<Sc26069> {
    if !open_activity(ctx, req.act_id) {
        return Some(Sc26069 {
            result: 1,
            summary: NinjaSummary {
                summary_pt: ninja_pt(0),
                award_list: Vec::new(),
                adjust: adjust(&City::default()),
            },
        });
    }
    let now = ctx.clock.unix_seconds();
    let enemies = rows(ctx, "activity_ninja_enemy")?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc.city_rebuild.clone().unwrap_or_default();
        let city = city_mut(&mut state, req.act_id);
        settle(ctx, city, now);
        let collected = city.summary_pt;
        city.pt = city.pt.saturating_add(collected);
        city.summary_pt = 0;
        let mut awards = Vec::new();
        for level in city.awarded_level.saturating_add(1)..=city.max_level {
            if let Some(list) = enemies
                .get(&level)
                .and_then(|row| row.get("first_drop_show"))
                .and_then(serde_json::Value::as_array)
            {
                for drop in list {
                    if let Some(values) = drop.as_array()
                        && values.len() >= 3
                    {
                        awards.push(Dropinfo {
                            r#type: values[0].as_u64().unwrap_or(0) as u32,
                            id: values[1].as_u64().unwrap_or(0) as u32,
                            number: values[2].as_u64().unwrap_or(0) as u32,
                        });
                    }
                }
            }
        }
        city.awarded_level = city.awarded_level.max(city.max_level);
        let summary = NinjaSummary {
            summary_pt: ninja_pt(collected),
            award_list: awards,
            adjust: adjust(city),
        };
        doc.city_rebuild = Some(state);
        Ok::<_, ()>(summary)
    })?;
    match result {
        Ok(summary) => Some(Sc26069 { result: 0, summary }),
        Err(_) => Some(Sc26069 {
            result: 1,
            summary: NinjaSummary {
                summary_pt: ninja_pt(0),
                award_list: Vec::new(),
                adjust: adjust(&City::default()),
            },
        }),
    }
}

fn choose_level(ctx: &Ctx<'_>, commander: Commander, req: Cs26070) -> Option<Sc26071> {
    let levels = rows(ctx, "activity_ninja_enemy")?;
    if !open_activity(ctx, req.act_id) || !levels.contains_key(&req.level) {
        return Some(Sc26071 {
            result: 1,
            adjust: adjust(&City::default()),
        });
    }
    let now = ctx.clock.unix_seconds();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc.city_rebuild.clone().unwrap_or_default();
        let city = city_mut(&mut state, req.act_id);
        settle(ctx, city, now);
        if !can_choose_level(city, req.level, levels) {
            return Err(());
        }
        city.cur_level = req.level;
        city.max_display = city.max_display.max(req.level);
        city.left_hp = 0;
        if city.fight_time != 0 {
            city.fight_time = now;
        }
        let adjustment = adjust(city);
        doc.city_rebuild = Some(state);
        Ok(adjustment)
    })?;
    match result {
        Ok(adjustment) => Some(Sc26071 {
            result: 0,
            adjust: adjustment,
        }),
        Err(_) => Some(Sc26071 {
            result: 1,
            adjust: adjust(&City::default()),
        }),
    }
}

fn start_fight(ctx: &Ctx<'_>, commander: Commander, req: Cs26072) -> Option<Sc26073> {
    if !open_activity(ctx, req.act_id) {
        return Some(Sc26073 {
            result: 1,
            adjust: None,
        });
    }
    let now = ctx.clock.unix_seconds();
    let city = ctx
        .player_state?
        .write(Some(commander.0), |doc| {
            let mut state = doc.city_rebuild.clone().unwrap_or_default();
            let city = city_mut(&mut state, req.act_id);
            if city.fight_time == 0 {
                city.fight_time = now;
                city.left_hp = 0;
            }
            let adjustment = adjust(city);
            doc.city_rebuild = Some(state);
            Ok::<_, ()>(adjustment)
        })?
        .ok()?;
    Some(Sc26073 {
        result: 0,
        adjust: Some(city),
    })
}

fn info(city: &City, data: &crate::player::gamedata::GameData) -> NinjaInfo {
    let mut builds = Vec::new();
    let mut roles = Vec::new();
    let mut recruits = Vec::new();
    for (id, unit) in &city.units {
        if !unit.done {
            recruits.push(NinjaRoleRecruit {
                id: *id,
                start_time: unit.start_time,
            });
        } else if data
            .city_rebuild_table("activity_ninja_building")
            .and_then(|rows| rows.get(id))
            .is_some_and(|row| number(row, "type") == 1)
        {
            builds.push(*id);
        } else {
            roles.push(*id);
        }
    }
    let buffs = data
        .city_rebuild_table("activity_ninja_buff")
        .map(|rows| {
            let mut groups = BTreeMap::<u32, (u32, u32)>::new();
            for (id, row) in rows {
                let group = number(row, "group");
                let level = number(row, "level");
                let current = city.buffs.get(&group).copied().unwrap_or(1);
                if group > 0 && level == current {
                    groups.insert(group, (level, *id));
                }
            }
            groups.values().map(|(_, id)| *id).collect()
        })
        .unwrap_or_default();
    NinjaInfo {
        pt: ninja_pt(city.pt),
        builds,
        roles,
        recruits,
        buffs,
        max_level: city.max_level,
        cur_level: city.cur_level.max(1),
        max_display: city.max_display,
        adjust: adjust(city),
        summary_pt: ninja_pt(city.summary_pt),
    }
}

fn get_data(ctx: &Ctx<'_>, commander: Commander, req: Cs26060) -> Option<Sc26061> {
    if ctx
        .gamedata
        .and_then(|data| data.city_rebuild_table("activity_ninja_city"))
        .is_none_or(|table| table.is_empty())
    {
        return crate::activity::atelier::city_rebuild_data(ctx, commander, req);
    }
    if !open_activity(ctx, req.act_id) {
        return Some(Sc26061 {
            result: 1,
            info: None,
        });
    }
    let state = ctx
        .player_state?
        .write(Some(commander.0), |doc| {
            let mut state = doc.city_rebuild.clone().unwrap_or_default();
            let city = city_mut(&mut state, req.act_id).clone();
            doc.city_rebuild = Some(state);
            Ok::<_, ()>(city)
        })?
        .ok()?;
    Some(Sc26061 {
        result: 0,
        info: Some(info(&state, ctx.gamedata?)),
    })
}

fn recruited(ctx: &Ctx<'_>, commander: Commander, req: Cs26062) -> Option<Sc26063> {
    if !open_activity(ctx, req.act_id)
        || req.roles.is_empty()
        || req.roles.iter().copied().collect::<BTreeSet<_>>().len() != req.roles.len()
    {
        return Some(Sc26063 {
            result: 1,
            adjust: adjust(&City::default()),
        });
    }
    let now = ctx.clock.unix_seconds();
    let building = rows(ctx, "activity_ninja_building")?;
    let levels = rows(ctx, "activity_ninja_city")?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc.city_rebuild.clone().unwrap_or_default();
        let city = city_mut(&mut state, req.act_id);
        for id in &req.roles {
            let Some(unit) = city.units.get(id) else {
                return Err(());
            };
            let duration = building.get(id).map(|row| number(row, "time")).unwrap_or(0);
            if unit.done || now.saturating_sub(unit.start_time) < duration {
                return Err(());
            }
        }
        for id in &req.roles {
            if let Some(unit) = city.units.get_mut(id) {
                unit.done = true;
            }
        }
        update_level(city, levels);
        let result_city = city.clone();
        doc.city_rebuild = Some(state);
        Ok(result_city)
    })?;
    let success = result.is_ok();
    let city = result.unwrap_or_default();
    Some(Sc26063 {
        result: u32::from(!success),
        adjust: adjust(&city),
    })
}

fn build(ctx: &Ctx<'_>, commander: Commander, req: Cs26064) -> Option<Sc26065> {
    if !open_activity(ctx, req.act_id) {
        return Some(Sc26065 {
            result: 1,
            adjust: adjust(&City::default()),
        });
    }
    let Some(row) = rows(ctx, "activity_ninja_building")?.get(&req.building_id) else {
        return Some(Sc26065 {
            result: 1,
            adjust: adjust(&City::default()),
        });
    };
    let cost = array(row, "pt_cost").get(2).copied().unwrap_or(0) as u64;
    let now = ctx.clock.unix_seconds();
    let city_levels = rows(ctx, "activity_ninja_city")?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc.city_rebuild.clone().unwrap_or_default();
        let city = city_mut(&mut state, req.act_id);
        if city.units.contains_key(&req.building_id) || cost > city.pt {
            return Err(());
        }
        let allowed = city_levels.values().any(|level| {
            number(level, "level") <= city.city_level.max(1)
                && array(level, "include").contains(&req.building_id)
        });
        if !allowed {
            return Err(());
        }
        city.pt -= cost;
        city.units.insert(
            req.building_id,
            Unit {
                start_time: now,
                done: number(row, "type") == 1,
            },
        );
        update_level(city, city_levels);
        let result_city = city.clone();
        doc.city_rebuild = Some(state);
        Ok(result_city)
    })?;
    let success = result.is_ok();
    let city = result.unwrap_or_default();
    Some(Sc26065 {
        result: u32::from(!success),
        adjust: adjust(&city),
    })
}

fn upgrade_buff(ctx: &Ctx<'_>, commander: Commander, req: Cs26066) -> Option<Sc26067> {
    if !open_activity(ctx, req.act_id) || req.count == 0 || req.count > 10 {
        return Some(Sc26067 {
            result: 1,
            adjust: adjust(&City::default()),
        });
    }
    let buffs = rows(ctx, "activity_ninja_buff")?;
    let levels = rows(ctx, "activity_ninja_city")?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc.city_rebuild.clone().unwrap_or_default();
        let city = city_mut(&mut state, req.act_id);
        let current = city.buffs.get(&req.group).copied().unwrap_or(1);
        let cap = levels
            .values()
            .find(|row| number(row, "level") == city.city_level.max(1))
            .and_then(|row| {
                array(row, "buff")
                    .get(req.group.saturating_sub(1) as usize)
                    .copied()
            })
            .unwrap_or(0);
        if req.group == 0 || current.saturating_add(req.count) > cap {
            return Err(());
        }
        let mut cost = 0u64;
        for level in current + 1..=current + req.count {
            let row = buffs
                .values()
                .find(|row| number(row, "group") == req.group && number(row, "level") == level)
                .ok_or(())?;
            let basic = row
                .get("basic_cost")
                .and_then(serde_json::Value::as_f64)
                .unwrap_or(0.0);
            let growth = row
                .get("cost")
                .and_then(serde_json::Value::as_str)
                .and_then(|v| v.parse::<f64>().ok())
                .unwrap_or(1.0);
            let discount_level = if req.group == 6 {
                level.saturating_sub(1)
            } else {
                city.buffs.get(&6).copied().unwrap_or(1)
            };
            let discount = (1.0 - param(ctx, 7) * f64::from(discount_level)).max(0.0);
            cost = cost.saturating_add(
                (basic * growth.powi(level.saturating_sub(1) as i32) * discount).ceil() as u64,
            );
        }
        if cost > city.pt {
            return Err(());
        }
        city.pt -= cost;
        city.buffs.insert(req.group, current + req.count);
        let result_city = city.clone();
        doc.city_rebuild = Some(state);
        Ok(result_city)
    })?;
    let success = result.is_ok();
    let city = result.unwrap_or_default();
    Some(Sc26067 {
        result: u32::from(!success),
        adjust: adjust(&city),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ninja_points_split_into_client_units() {
        assert_eq!(
            ninja_pt(1_234_567_890),
            NinjaPt {
                b: 1,
                m: 234,
                k: 567_890
            }
        );
    }

    #[test]
    fn city_state_rejects_invalid_and_oversized_sections() {
        let mut state = CityRebuildState::default();
        state.cities.insert(0, City::default());
        assert!(!state.valid());
        state.cities.clear();
        assert!(state.valid());
    }

    #[test]
    fn city_defense_can_select_only_defeated_waves_and_the_next_wave() {
        let enemies = BTreeMap::from([
            (1, serde_json::json!({})),
            (2, serde_json::json!({})),
            (3, serde_json::json!({})),
        ]);
        let city = City {
            max_level: 1,
            ..City::default()
        };
        assert!(can_choose_level(&city, 1, &enemies));
        assert!(can_choose_level(&city, 2, &enemies));
        assert!(!can_choose_level(&city, 3, &enemies));
    }
}
