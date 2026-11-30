use crate::island::config::IslandConfig;
use crate::island::wild::{self as island_wild, WildState};
use crate::network::router::{Commander, Ctx};
use crate::proto::*;

const BASE_EFFICIENCY: u32 = 10;
const WORKER_ID: u32 = 1;

macro_rules! packet {
    ($name:ident, $req:ty, $resp:ty, $id:expr) => {
        pub struct $name;
        impl crate::packet::Packet for $name {
            const REQUEST: u16 = $id;
            const RESPONSE: u16 = $id + 1;
            type Request = $req;
            type Response = $resp;
        }
    };
}
packet!(Complete, Cs21533, Sc21534, 21533);
packet!(Add, Cs21537, Sc21538, 21537);
packet!(Auto, Cs21539, Sc21540, 21539);
packet!(List, Cs21541, Sc21542, 21541);

fn complete_inner(s: &mut Sc21201, c: &IslandConfig, id: u32) -> Option<()> {
    let collect = &mut s.island.private_data.as_mut()?.collect_sys;
    let fragments: Vec<_> = c
        .wild_fragments
        .iter()
        .filter(|(_, f)| f.collection_id == id)
        .map(|(id, _)| *id)
        .collect();
    let item = collect.collect_item.iter_mut().find(|x| x.id == id)?;
    if fragments.is_empty()
        || !fragments.iter().all(|id| item.had_fragment.contains(id))
        || collect.finish_list.contains(&id)
    {
        return None;
    }
    item.had_fragment.clear();
    collect.finish_list.push(id);
    Some(())
}
pub fn complete(ctx: &Ctx<'_>, commander: Commander, req: Cs21533) -> Option<Sc21534> {
    let r = crate::island::order_ops::transaction(ctx, commander, |s, c, _| {
        complete_inner(s, c, req.collect_id)
    })?;
    Some(Sc21534 {
        result: u32::from(r.is_err()),
    })
}
fn add_inner(s: &mut Sc21201, c: &IslandConfig, now: u32, req: &Cs21537) -> Option<Sc21538> {
    let public = &mut s.island.public_data;
    let build = public
        .build_list
        .iter_mut()
        .find(|b| b.id == req.build_id)?;
    let a = build
        .ship_appoint_list
        .iter_mut()
        .find(|a| a.id == req.area_id)?;
    let f = c.formulas.get(&a.formula_id)?;
    let mut extra = build
        .appoint_list
        .iter()
        .find(|area| area.id == req.area_id)
        .map_or_else(Default::default, |area| c.ranch_extra(area));
    let mut end = a.start_time;
    let done = a
        .cost_time_list
        .iter()
        .take_while(|t| {
            end = end.saturating_add(**t);
            end <= now
        })
        .count() as u32;
    let left = a.cost_time_list.len() as u32 - done;
    if req.add_num == 0 || left == 0 || left + req.add_num > f.production_limit.max(1) {
        return None;
    }
    let ship = public
        .ship_sys
        .ship_list
        .iter_mut()
        .find(|ship| ship.id == a.ship_id);
    if a.ship_id != WORKER_ID {
        let ship = ship?;
        ship.power = ship.power.checked_sub(
            c.delegation_power(ship, req.build_id, f.stamina_cost)
                .checked_mul(req.add_num)?,
        )?;
        ship.recover_time = a
            .start_time
            .saturating_add(a.cost_time_list.iter().sum::<u32>())
            .saturating_add(
                (f.workload
                    / c.number("base_efficiency")
                        .unwrap_or(BASE_EFFICIENCY)
                        .max(1))
                .saturating_mul(req.add_num),
            );
    }
    let items = &mut s.island.private_data.as_mut()?.item_list;
    for [id, n] in &f.commission_cost {
        let item = items.iter_mut().find(|x| x.id == *id)?;
        item.num = item
            .num
            .checked_sub(n.checked_add(extra.cost_extra)?.checked_mul(req.add_num)?)?;
    }
    items.retain(|x| x.num > 0);
    let times = vec![
        f.workload
            / c.number("base_efficiency")
                .unwrap_or(BASE_EFFICIENCY)
                .max(1);
        req.add_num as usize
    ];
    extra.num = 1;
    let times_extra = if !a.times_extra.is_empty() || extra.main_extra != 0 || extra.cost_extra != 0
    {
        a.times_extra
            .resize(a.cost_time_list.len(), PbIslandPartEffect::default());
        let extras = vec![extra; req.add_num as usize];
        a.times_extra.extend_from_slice(&extras);
        extras
    } else {
        Vec::new()
    };
    a.cost_time_list.extend_from_slice(&times);
    a.max_times += req.add_num;
    Some(Sc21538 {
        result: 0,
        cost_time_list: times,
        times_extra,
    })
}
pub fn add(ctx: &Ctx<'_>, commander: Commander, req: Cs21537) -> Option<Sc21538> {
    Some(
        crate::island::order_ops::transaction(ctx, commander, |s, c, n| add_inner(s, c, n, &req))?
            .unwrap_or(Sc21538 {
                result: 1,
                ..Default::default()
            }),
    )
}
fn gathers(
    s: &Sc21201,
    w: &WildState,
    c: &IslandConfig,
    now: u32,
    region: &str,
) -> Vec<PbIslandWildGather> {
    c.wild_gathers
        .iter()
        .filter_map(|(&id, row)| {
            if !island_wild::visible(s, c, row, now, region) {
                return None;
            }
            let until = w.taken.get(&id).copied().unwrap_or(0);
            Some(PbIslandWildGather {
                id,
                pos: island_wild::position(&row.object_list, id, until)?,
                state: u32::from(until > now),
                mark: 0,
                refresh_time: if until > now { until } else { 0 },
            })
        })
        .collect()
}
pub fn list(ctx: &Ctx<'_>, commander: Commander, _req: Cs21541) -> Option<Sc21542> {
    Some(
        match island_wild::update(ctx, commander, |s, w, c, n, r| Some(gathers(s, w, c, n, r)))? {
            Ok(gather_list) => Sc21542 {
                result: 0,
                gather_list,
            },
            Err(_) => Sc21542 {
                result: 1,
                gather_list: vec![],
            },
        },
    )
}
fn auto_inner(
    s: &mut Sc21201,
    w: &mut WildState,
    c: &IslandConfig,
    now: u32,
    region: &str,
    req: &Cs21539,
) -> Option<Sc21540> {
    if !(1..=3).contains(&req.r#type) || req.ship_list.is_empty() || req.ship_list.len() > 3 {
        return None;
    }
    for (i, id) in req.ship_list.iter().enumerate() {
        let ship = s
            .island
            .public_data
            .ship_sys
            .ship_list
            .iter()
            .find(|x| x.id == *id)?;
        if req.ship_list[..i].contains(id) || ship.work_place.r#type != 0 {
            return None;
        }
    }
    let ids: Vec<u32> = if req.r#type >= 2 {
        gathers(s, w, c, now, region)
            .into_iter()
            .filter(|x| x.state == 0)
            .map(|x| x.id)
            .collect()
    } else {
        vec![]
    };
    let mut nodes = Vec::new();
    if req.r#type == 1 || req.r#type == 3 {
        for build in &s.island.public_data.build_list {
            if ![401, 402].contains(&build.id) {
                continue;
            }
            if let Some(col) = &build.build_collect {
                let taken = if col.refresh_time <= now {
                    0
                } else {
                    col.get_num as usize
                };
                for id in col
                    .collect_list
                    .iter()
                    .take(col.collect_list.len().saturating_sub(taken))
                {
                    let allowed = c
                        .setting_value("mining_default_slot")
                        .and_then(|v| v.as_array())
                        .and_then(|rows| {
                            rows.iter().find(|r| {
                                r.get(0).and_then(|v| v.as_u64()) == Some(build.id as u64)
                            })
                        })
                        .and_then(|r| r.get(1))
                        .and_then(|v| v.as_array())
                        .is_some_and(|ids| ids.iter().any(|v| v.as_u64() == Some(*id as u64)));
                    if allowed {
                        nodes.push((build.id, *id));
                    }
                }
            }
        }
    }
    if ids.is_empty() && nodes.is_empty() {
        return None;
    }
    let mut coin = 0u32;
    let mut energy = 0u32;
    let mut exp = 0u32;
    for id in &ids {
        let v = &c.wild_gathers.get(id)?.auto_parameters;
        coin += v.first().copied().unwrap_or(0);
        energy += v.get(1).copied().unwrap_or(0);
        exp += v.get(2).copied().unwrap_or(0);
    }
    for (place, _) in &nodes {
        if let Some(row) = c
            .setting_value("mining_auto_parameters")
            .and_then(|v| v.as_array())
            .and_then(|rows| {
                rows.iter()
                    .find(|r| r.get(0).and_then(|v| v.as_u64()) == Some(*place as u64))
            })
            .and_then(|r| r.as_array())
        {
            coin += row.get(1).and_then(|x| x.as_u64()).unwrap_or(0) as u32;
            energy += row.get(2).and_then(|x| x.as_u64()).unwrap_or(0) as u32;
            exp += row.get(3).and_then(|x| x.as_u64()).unwrap_or(0) as u32;
        }
    }
    let items = &mut s.island.private_data.as_mut()?.item_list;
    if coin > 0 {
        let gold = items.iter_mut().find(|x| x.id == 1)?;
        gold.num = gold.num.checked_sub(coin)?;
    }
    let available: u32 = req
        .ship_list
        .iter()
        .filter_map(|id| {
            s.island
                .public_data
                .ship_sys
                .ship_list
                .iter()
                .find(|x| x.id == *id)
        })
        .map(|x| x.power)
        .sum();
    if available < energy {
        return None;
    }
    let mut left = energy;
    let mut ships = vec![];
    for id in &req.ship_list {
        let ship = s
            .island
            .public_data
            .ship_sys
            .ship_list
            .iter_mut()
            .find(|x| x.id == *id)?;
        let used = left.min(ship.power);
        left -= used;
        ship.power -= used;
        let gained = exp.saturating_mul(used).checked_div(energy).unwrap_or(0);
        ship.exp += gained;
        ship.recover_time = now;
        ships.push(PbGatherShip {
            ship_id: *id,
            cur_power: ship.power,
            recover_time: now,
            add_exp: gained,
        });
    }
    let mut drops = vec![];
    let mut builds = vec![];
    for (place, id) in nodes {
        let response = crate::island::production::collect_inner(
            s,
            c,
            now,
            &Cs21507 {
                r#type: 1,
                build_id: place,
                area_id: id,
            },
        )?;
        drops.extend(response.drop_list);
        if !builds.iter().any(|x: &PbBuildRefresh| x.build_id == place) {
            builds.push(PbBuildRefresh {
                build_id: place,
                refresh_time: response.refresh_time,
            });
        }
    }
    for id in &ids {
        drops.extend(island_wild::take(s, w, c, now, region, *id)?);
    }
    Some(Sc21540 {
        result: 0,
        drop_list: drops,
        ship_list: ships,
        gather_list: ids,
        build_refresh: builds,
        cost_gold: coin,
    })
}
pub fn auto(ctx: &Ctx<'_>, commander: Commander, req: Cs21539) -> Option<Sc21540> {
    Some(
        island_wild::update(ctx, commander, |s, w, c, n, r| {
            auto_inner(s, w, c, n, r, &req)
        })?
        .unwrap_or(Sc21540 {
            result: 1,
            ..Default::default()
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use prost::Message;

    #[test]
    fn island_auto_collection_and_delegation_flow() {
        let path = std::env::temp_dir().join(format!("shokaku-auto-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        for (name, data) in [
            (
                "island_wild_gather",
                r#"{"1":{"ability_id":0,"activity_id":0,"icon":"IslandProps/item_2606","object_list":[100],"show":1,"auto_parameters":[10,2,4]}}"#,
            ),
            (
                "island_collect_fragment",
                r#"{"2":{"collection_id":3,"task":0,"object_list":[101],"show":1}}"#,
            ),
            (
                "island_formula",
                r#"{"101":{"workload":1000,"stamina_cost":2,"production_limit":12,"commission_cost":[[10,2]]}}"#,
            ),
        ] {
            std::fs::write(path.join(format!("{name}.json")), data).unwrap();
        }
        let c = IslandConfig::load(&path).unwrap();
        let mut s = crate::island::snapshot::initial(7, None);
        s.island.public_data.ship_sys.ship_list.push(PbIslandShip {
            id: 9,
            power: 20,
            ..Default::default()
        });
        s.island.public_data.build_list.push(PbIslandBuild {
            id: 101,
            ship_appoint_list: vec![PbIslandShipAppoint {
                id: 10,
                ship_id: 1,
                formula_id: 101,
                max_times: 1,
                start_time: 100,
                cost_time_list: vec![100],
                ..Default::default()
            }],
            ..Default::default()
        });
        let private = s.island.private_data.as_mut().unwrap();
        private.item_list.extend([
            PbIslandItem { id: 1, num: 100 },
            PbIslandItem { id: 10, num: 10 },
        ]);
        private.collect_sys.collect_item.push(PbIslandCollectItem {
            id: 3,
            had_fragment: vec![2],
        });
        complete_inner(&mut s, &c, 3).unwrap();
        let added = add_inner(
            &mut s,
            &c,
            110,
            &Cs21537 {
                build_id: 101,
                area_id: 10,
                add_num: 2,
            },
        )
        .unwrap();
        assert_eq!(added.cost_time_list, vec![100, 100]);
        let mut wild = WildState::default();
        assert_eq!(gathers(&s, &wild, &c, 110, "JP")[0].state, 0);
        let result = auto_inner(
            &mut s,
            &mut wild,
            &c,
            110,
            "JP",
            &Cs21539 {
                r#type: 2,
                ship_list: vec![9],
            },
        )
        .unwrap();
        assert_eq!(result.gather_list, vec![1]);
        assert_eq!(result.cost_gold, 10);
        assert_eq!(result.ship_list[0].cur_power, 18);
        assert_eq!(gathers(&s, &wild, &c, 111, "JP")[0].state, 1);
        let saved = Sc21201::decode(s.encode_to_vec().as_slice()).unwrap();
        let private = saved.island.private_data.unwrap();
        assert_eq!(private.collect_sys.finish_list, vec![3]);
        assert_eq!(
            private.item_list.iter().find(|x| x.id == 10).unwrap().num,
            6
        );
        assert_eq!(
            private.item_list.iter().find(|x| x.id == 2606).unwrap().num,
            1
        );
        assert_eq!(
            saved.island.public_data.build_list[0].ship_appoint_list[0].cost_time_list,
            vec![100, 100, 100]
        );
        std::fs::remove_dir_all(path).unwrap();
    }
}
