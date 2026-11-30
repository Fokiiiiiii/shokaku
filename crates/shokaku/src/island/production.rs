use crate::island::config::{Formula, IslandConfig};
use crate::island::order_ops::transaction;
use crate::network::router::{Commander, Ctx};
use crate::proto::*;

const BASE_EFFICIENCY: u32 = 10;
const NODE_RECOVERY: u32 = 10800;
const ISLAND_ITEM: u32 = 41;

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
packet!(Finish, Cs21503, Sc21504, 21503);
packet!(Award, Cs21505, Sc21506, 21505);
packet!(Collect, Cs21507, Sc21508, 21507);
packet!(Plant, Cs21509, Sc21510, 21509);

fn add(items: &mut Vec<PbIslandItem>, id: u32, num: u32) {
    if let Some(item) = items.iter_mut().find(|x| x.id == id) {
        item.num = item.num.saturating_add(num);
    } else if num > 0 {
        items.push(PbIslandItem { id, num });
    }
}
fn done(a: &PbIslandShipAppoint, now: u32) -> usize {
    let mut end = a.start_time;
    a.cost_time_list
        .iter()
        .take_while(|duration| {
            end = end.saturating_add(**duration);
            end <= now
        })
        .count()
}
fn product(formula: &Formula, cycles: u32, hand: bool) -> Vec<Dropinfo> {
    let pairs = if hand && !formula.drop_display.is_empty() {
        &formula.drop_display
    } else {
        &formula.commission_product
    };
    pairs
        .iter()
        .map(|[id, num]| Dropinfo {
            r#type: ISLAND_ITEM,
            id: *id,
            number: num.saturating_mul(cycles),
        })
        .collect()
}
fn grant(s: &mut Sc21201, drops: &[Dropinfo]) -> Option<()> {
    let items = &mut s.island.private_data.as_mut()?.item_list;
    for d in drops {
        add(items, d.id, d.number);
    }
    Some(())
}
fn finish_inner(s: &mut Sc21201, c: &IslandConfig, now: u32, req: &Cs21503) -> Option<Sc21504> {
    let build = s
        .island
        .public_data
        .build_list
        .iter_mut()
        .find(|b| b.id == req.build_id)?;
    let index = build
        .ship_appoint_list
        .iter()
        .position(|a| a.id == req.area_id)?;
    let a = build.ship_appoint_list.remove(index);
    let f = c.formulas.get(&a.formula_id)?;
    let count = done(&a, now) as u32;
    let left = a.cost_time_list.len() as u32 - count;
    let exp = f.ship_exp.saturating_mul(a.get_times + count);
    let mut awards = Vec::new();
    if count > 0 {
        let award = PbIslandAppointAreaAward {
            id: a.id,
            ship_id: a.ship_id,
            exp,
            formula_id: a.formula_id,
            formula_drop_list: vec![PbFormulaDropInfo {
                id: a.formula_id,
                num: count,
            }],
            main_num: a
                .times_extra
                .iter()
                .take(count as usize)
                .map(|row| row.main_extra)
                .sum(),
            other_num: 0,
        };
        build.award_list.push(award.clone());
        awards.push(award);
    }
    let mut energy = 0;
    let mut recover = 0;
    if let Some(ship) = s
        .island
        .public_data
        .ship_sys
        .ship_list
        .iter_mut()
        .find(|x| x.id == a.ship_id)
    {
        super::ship_care::grant_exp(ship, c, exp)?;
        ship.power = ship
            .power
            .saturating_add(
                c.delegation_power(ship, req.build_id, f.stamina_cost)
                    .saturating_mul(left),
            )
            .min(c.ship_max_power(ship));
        ship.work_place = PbShipWorkPlace::default();
        if left > 0 {
            ship.recover_time = now;
        }
        energy = ship.power;
        recover = ship.recover_time;
    }
    let items = &mut s.island.private_data.as_mut()?.item_list;
    let extra_cost: u32 = a
        .times_extra
        .iter()
        .skip(count as usize)
        .map(|row| row.cost_extra)
        .sum();
    for [id, num] in &f.commission_cost {
        add(
            items,
            *id,
            num.saturating_mul(left).saturating_add(extra_cost),
        );
    }
    Some(Sc21504 {
        result: 0,
        ship_id: a.ship_id,
        cur_energy: energy,
        add_exp: exp,
        recover_time: recover,
        award: awards,
        return_num: left,
    })
}
fn award_inner(s: &mut Sc21201, c: &IslandConfig, now: u32, req: &Cs21505) -> Option<Sc21506> {
    let build = s
        .island
        .public_data
        .build_list
        .iter_mut()
        .find(|b| b.id == req.build_id)?;
    let (formula_id, count, start_time, rest_time_list, get_times, main_extra) = match req.r#type {
        1 => {
            let a = build
                .ship_appoint_list
                .iter_mut()
                .find(|a| a.id == req.area_id)?;
            let count = done(a, now);
            if count == 0 {
                return None;
            }
            a.start_time = a
                .start_time
                .saturating_add(a.cost_time_list[..count].iter().sum::<u32>());
            a.cost_time_list.drain(..count);
            let extra = count.min(a.times_extra.len());
            let main_extra = a.times_extra.drain(..extra).map(|row| row.main_extra).sum();
            a.get_times += count as u32;
            (
                a.formula_id,
                count as u32,
                a.start_time,
                a.cost_time_list.clone(),
                count as u32,
                main_extra,
            )
        }
        2 => {
            let i = build.award_list.iter().position(|a| a.id == req.area_id)?;
            let a = build.award_list.remove(i);
            (
                a.formula_id,
                a.formula_drop_list.first().map_or(a.main_num, |x| x.num),
                0,
                vec![],
                a.formula_drop_list.first().map_or(0, |x| x.num),
                a.main_num,
            )
        }
        _ => return None,
    };
    let area = build
        .appoint_list
        .iter_mut()
        .find(|a| a.id == req.area_id)?;
    if let Some(entry) = area.formula_list.iter_mut().find(|x| x.id == formula_id) {
        entry.num += count;
    } else {
        area.formula_list.push(PbUseFormula {
            id: formula_id,
            num: count,
        });
    }
    let f = c.formulas.get(&formula_id)?;
    let mut drops = product(f, count, false);
    if let Some(main) = drops.first_mut() {
        main.number = main.number.saturating_add(main_extra);
    }
    grant(s, &drops)?;
    if count != 0 && req.build_id == super::buildings::TECHNOLOGY_SITE {
        let (&id, tech) = c
            .technologies
            .iter()
            .find(|(_, tech)| tech.formula_id == formula_id)?;
        let public = &mut s.island.public_data;
        super::plant_tech::record_finish(&mut public.tech, id, tech, count);
        drops.extend(super::plant_tech::production_rewards(public, c, id));
    }
    let points = f.pt_award.saturating_mul(count);
    let private = s.island.private_data.as_mut()?;
    private.season.pt = private.season.pt.saturating_add(points);
    Some(Sc21506 {
        result: 0,
        drop_list: drops,
        get_times,
        pt_award: points,
        formula_id,
        rest_time_list,
        start_time,
    })
}
pub(crate) fn collect_inner(
    s: &mut Sc21201,
    c: &IslandConfig,
    now: u32,
    req: &Cs21507,
) -> Option<Sc21508> {
    let slot = c.production_slots.get(&req.area_id)?;
    if slot.place != req.build_id {
        return None;
    }
    let f = c.formulas.get(slot.formula.first()?)?;
    let build = s
        .island
        .public_data
        .build_list
        .iter_mut()
        .find(|b| b.id == req.build_id)?;
    let collect = build.build_collect.as_mut()?;
    if collect.refresh_time <= now {
        collect.get_num = 0;
    }
    let i = collect
        .collect_list
        .iter()
        .position(|id| *id == req.area_id)?;
    match req.r#type {
        1 if i < collect
            .collect_list
            .len()
            .saturating_sub(collect.get_num as usize) =>
        {
            if collect.get_num == 0 {
                collect.refresh_time = now
                    .saturating_add(c.number("mining_recovery_tim_new").unwrap_or(NODE_RECOVERY));
            }
            collect.get_num += 1;
            let id = collect.collect_list.remove(i);
            collect.collect_list.push(id);
        }
        2 => {
            collect.collect_list.remove(i);
        }
        _ => return None,
    }
    let refresh_time = collect.refresh_time;
    let drops = product(f, 1, true);
    grant(s, &drops)?;
    Some(Sc21508 {
        result: 0,
        refresh_time,
        drop_list: drops,
    })
}
fn plant_inner(s: &mut Sc21201, c: &IslandConfig, now: u32, req: &Cs21509) -> Option<Sc21510> {
    let f = c.formulas.get(&req.formula_id)?;
    if req.slot_list.is_empty() {
        return None;
    }
    let build = s
        .island
        .public_data
        .build_list
        .iter_mut()
        .find(|b| b.id == req.build_id)?;
    for (i, id) in req.slot_list.iter().enumerate() {
        let slot = c.production_slots.get(id)?;
        if slot.place != req.build_id
            || !slot.formula.contains(&req.formula_id)
            || req.slot_list[..i].contains(id)
            || !build.hand_list.iter().any(|a| a.id == *id && a.state == 0)
        {
            return None;
        }
    }
    let items = &mut s.island.private_data.as_mut()?.item_list;
    for [id, num] in &f.cost {
        let item = items.iter_mut().find(|x| x.id == *id)?;
        item.num = item
            .num
            .checked_sub(num.checked_mul(req.slot_list.len() as u32)?)?;
    }
    items.retain(|x| x.num > 0);
    let duration = f.workload
        / c.number("base_efficiency")
            .unwrap_or(BASE_EFFICIENCY)
            .max(1);
    let mut hand_list = Vec::new();
    for id in &req.slot_list {
        let area = build.hand_list.iter_mut().find(|a| a.id == *id)?;
        *area = PbIslandHandArea {
            id: *id,
            state: 1,
            formula_id: req.formula_id,
            start_time: now,
            end_time: now.saturating_add(duration),
        };
        hand_list.push(area.clone());
    }
    Some(Sc21510 {
        result: 0,
        hand_list,
    })
}
macro_rules! handler {
    ($name:ident, $inner:ident, $req:ty, $resp:ident) => {
        pub fn $name(ctx: &Ctx<'_>, commander: Commander, req: $req) -> Option<$resp> {
            Some(
                transaction(ctx, commander, |s, c, now| $inner(s, c, now, &req))?.unwrap_or_else(
                    |_| $resp {
                        result: 1,
                        ..Default::default()
                    },
                ),
            )
        }
    };
}
handler!(finish, finish_inner, Cs21503, Sc21504);
handler!(award, award_inner, Cs21505, Sc21506);
handler!(collect, collect_inner, Cs21507, Sc21508);
handler!(plant, plant_inner, Cs21509, Sc21510);

#[cfg(test)]
mod tests {
    use super::*;
    use prost::Message;

    #[test]
    fn research_awards_record_once_and_repeat_completions() {
        let path =
            std::env::temp_dir().join(format!("shokaku-research-award-{}", std::process::id()));
        std::fs::create_dir(&path).unwrap();
        for (file, json) in [
            (
                "island_technology_template",
                r#"{"220101":{"formula_id":1,"island_level":1,"auto_finish":1},"30":{"formula_id":2,"island_level":1,"auto_finish":1,"tech_repeat":[1,0]}}"#,
            ),
            (
                "island_formula",
                r#"{"1":{"workload":10,"stamina_cost":1,"production_limit":1},"2":{"workload":10,"stamina_cost":1,"production_limit":10}}"#,
            ),
            (
                "island_ability_template",
                r#"{"99011":{"type":9,"effect":9011}}"#,
            ),
        ] {
            std::fs::write(path.join(format!("{file}.json")), json).unwrap();
        }
        let c = IslandConfig::load(&path).unwrap();
        let mut s = crate::island::snapshot::initial(7, None);
        s.island.public_data.build_list.push(PbIslandBuild {
            id: 702,
            appoint_list: vec![PbIslandAppointArea {
                id: 70201,
                ..Default::default()
            }],
            ship_appoint_list: vec![PbIslandShipAppoint {
                id: 70201,
                formula_id: 1,
                start_time: 1,
                cost_time_list: vec![1],
                ..Default::default()
            }],
            ..Default::default()
        });
        let req = Cs21505 {
            build_id: 702,
            area_id: 70201,
            r#type: 1,
        };
        let first = award_inner(&mut s, &c, 2, &req).unwrap();
        assert_eq!(
            first.drop_list,
            vec![Dropinfo {
                r#type: 43,
                id: 99011,
                number: 1
            }]
        );
        assert!(award_inner(&mut s, &c, 2, &req).is_none());
        let a = &mut s.island.public_data.build_list[0].ship_appoint_list[0];
        a.formula_id = 2;
        a.cost_time_list = vec![1, 1, 1];
        award_inner(&mut s, &c, 4, &req).unwrap();
        award_inner(&mut s, &c, 5, &req).unwrap();
        let saved = Sc21201::decode(s.encode_to_vec().as_slice()).unwrap();
        assert_eq!(saved.island.public_data.tech.finish_list, [220101]);
        assert_eq!(
            saved.island.public_data.tech.repeat_finish_list,
            [PbRepeatFinish { id: 30, num: 3 }]
        );
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn island_production_plant_collect_and_delegation_flow() {
        let path = std::env::temp_dir().join(format!("shokaku-production-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(path.join("island_production_slot.json"), r#"{"10":{"place":101,"formula":[101001]},"11":{"place":101,"formula":[101001]},"12":{"place":101,"formula":[101001]}}"#).unwrap();
        std::fs::write(path.join("island_formula.json"), r#"{"101001":{"workload":1000,"stamina_cost":2,"production_limit":12,"cost":[[1,1]],"commission_cost":[[1,2]],"commission_product":[[2,10]],"drop_display":[[2,3]],"ship_exp":5,"pt_award":2}}"#).unwrap();
        std::fs::write(
            path.join("island_chara_template.json"),
            r#"{"10110":{"power":100,"upgrade_level":[10,4],"upgrade_material":[],"upgrade_power":[]}}"#,
        )
        .unwrap();
        std::fs::write(
            path.join("island_chara_level.json"),
            r#"{"1":{"level_up_exp":10},"2":{"level_up_exp":20}}"#,
        )
        .unwrap();
        let c = IslandConfig::load(&path).unwrap();
        let mut s = crate::island::snapshot::initial(7, None);
        s.island.public_data.ship_sys.ship_list.push(PbIslandShip {
            id: 10110,
            lv: 1,
            exp: 3,
            break_lv: 1,
            ..Default::default()
        });
        s.island.public_data.build_list.push(PbIslandBuild {
            id: 101,
            appoint_list: vec![PbIslandAppointArea {
                id: 10,
                ..Default::default()
            }],
            hand_list: vec![PbIslandHandArea {
                id: 11,
                ..Default::default()
            }],
            build_collect: Some(PbIslandBuildCollect {
                collect_list: vec![12],
                ..Default::default()
            }),
            ship_appoint_list: vec![PbIslandShipAppoint {
                id: 10,
                ship_id: 10110,
                formula_id: 101001,
                max_times: 2,
                start_time: 100,
                cost_time_list: vec![100, 100],
                ..Default::default()
            }],
            ..Default::default()
        });
        s.island
            .private_data
            .as_mut()
            .unwrap()
            .item_list
            .push(PbIslandItem { id: 1, num: 10 });
        let planted = plant_inner(
            &mut s,
            &c,
            100,
            &Cs21509 {
                build_id: 101,
                slot_list: vec![11],
                formula_id: 101001,
            },
        )
        .unwrap();
        assert_eq!(planted.hand_list[0].end_time, 200);
        let collected = collect_inner(
            &mut s,
            &c,
            100,
            &Cs21507 {
                r#type: 1,
                build_id: 101,
                area_id: 12,
            },
        )
        .unwrap();
        assert_eq!(collected.drop_list[0].number, 3);
        let halfway = award_inner(
            &mut s,
            &c,
            200,
            &Cs21505 {
                r#type: 1,
                build_id: 101,
                area_id: 10,
            },
        )
        .unwrap();
        assert_eq!(halfway.drop_list[0].number, 10);
        assert_eq!(halfway.rest_time_list, vec![100]);
        let ended = finish_inner(
            &mut s,
            &c,
            300,
            &Cs21503 {
                build_id: 101,
                area_id: 10,
            },
        )
        .unwrap();
        assert_eq!(ended.add_exp, 10);
        assert_eq!(ended.award.len(), 1);
        let final_award = award_inner(
            &mut s,
            &c,
            300,
            &Cs21505 {
                r#type: 2,
                build_id: 101,
                area_id: 10,
            },
        )
        .unwrap();
        assert_eq!(final_award.drop_list[0].number, 10);
        let saved = Sc21201::decode(s.encode_to_vec().as_slice()).unwrap();
        let ship = &saved.island.public_data.ship_sys.ship_list[0];
        assert_eq!((ship.lv, ship.exp), (2, 3));
        let private = saved.island.private_data.unwrap();
        assert_eq!(
            private.item_list.iter().find(|x| x.id == 2).unwrap().num,
            23
        );
        assert_eq!(private.season.pt, 4);
        std::fs::remove_dir_all(path).unwrap();
    }
}
