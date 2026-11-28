use crate::island::config::IslandConfig;
use crate::island::order_ops::transaction;
use crate::network::router::{Commander, Ctx};
use crate::proto::*;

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
packet!(Harvest, Cs21511, Sc21512, 21511);
packet!(Stop, Cs21516, Sc21517, 21516);
packet!(Unlock, Cs21520, Sc21521, 21520);
packet!(Finish, Cs21522, Sc21523, 21522);

fn fields(
    s: &mut Sc21201,
    c: &IslandConfig,
    now: u32,
    build_id: u32,
    ids: &[u32],
    harvest: bool,
) -> Option<Vec<Dropinfo>> {
    if ids.is_empty() {
        return None;
    }
    let build = s
        .island
        .public_data
        .build_list
        .iter_mut()
        .find(|b| b.id == build_id)?;
    let mut drops = Vec::new();
    for (i, id) in ids.iter().enumerate() {
        if ids[..i].contains(id) {
            return None;
        }
        let area = build
            .hand_list
            .iter_mut()
            .find(|a| a.id == *id && a.state == 1)?;
        if harvest {
            if area.end_time > now {
                return None;
            }
            let formula = c.formulas.get(&area.formula_id)?;
            let products = if formula.drop_display.is_empty() {
                &formula.commission_product
            } else {
                &formula.drop_display
            };
            drops.extend(products.iter().map(|[id, number]| Dropinfo {
                r#type: 41,
                id: *id,
                number: *number,
            }));
        }
        *area = PbIslandHandArea {
            id: *id,
            ..Default::default()
        };
    }
    let items = &mut s.island.private_data.as_mut()?.item_list;
    for drop in &drops {
        if let Some(item) = items.iter_mut().find(|x| x.id == drop.id) {
            item.num += drop.number;
        } else {
            items.push(PbIslandItem {
                id: drop.id,
                num: drop.number,
            });
        }
    }
    Some(drops)
}
fn unlock_inner(s: &mut Sc21201, c: &IslandConfig, id: u32) -> Option<()> {
    let tech = c.technologies.get(&id)?;
    let ability = u32::try_from(c.formulas.get(&tech.formula_id)?.unlock_type).ok()?;
    let p = &mut s.island.public_data;
    if ability == 0 || p.ability_list.contains(&ability) || p.level < tech.island_level {
        return None;
    }
    for [kind, value] in &tech.sys_unlock {
        let valid = match kind {
            0 => p.level >= tech.island_level,
            1 => p.task_info.task_id_list_finish.contains(value),
            2 => p.ability_list.contains(value),
            3 => {
                p.tech.finish_list.contains(value)
                    || p.tech
                        .repeat_finish_list
                        .iter()
                        .any(|x| x.id == *value && x.num > 0)
            }
            _ => false,
        };
        if !valid {
            return None;
        }
    }
    p.ability_list.push(ability);
    Some(())
}
fn finish_inner(s: &mut Sc21201, c: &IslandConfig, id: u32) -> Option<()> {
    let tech = c.technologies.get(&id)?;
    let ability = u32::try_from(c.formulas.get(&tech.formula_id)?.unlock_type).ok()?;
    let p = &mut s.island.public_data;
    if tech.auto_finish != 0
        || (ability != 0 && !p.ability_list.contains(&ability))
        || p.tech.finish_list.contains(&id)
        || p.tech
            .repeat_finish_list
            .iter()
            .any(|x| x.id == id && x.num > 0)
    {
        return None;
    }
    record_finish(&mut p.tech, id, tech, 1);
    Some(())
}

pub(crate) fn production_rewards(
    public: &mut PbIslandPublic,
    config: &IslandConfig,
    tech_id: u32,
) -> Vec<Dropinfo> {
    let (kind, effect) = match tech_id {
        520001 => (2, 602),
        530001 => (2, 603),
        540001 => (2, 604),
        _ => (
            9,
            match tech_id {
                140101 => 70202,
                210101..=210104 => 9021 + tech_id - 210101,
                220101..=220104 => 9011 + tech_id - 220101,
                310101..=310104 => 9001 + tech_id - 310101,
                320101..=320102 => 9111 + tech_id - 320101,
                330101..=330104 => 9101 + tech_id - 330101,
                510101 => 9062,
                520101 => 9072,
                530101 => 9082,
                540101 => 9092,
                620101 => 9042,
                630101 => 9202,
                640101 => 9204,
                650101 => 9206,
                660101 => 9208,
                _ => return Vec::new(),
            },
        ),
    };
    let Some((&id, _)) = config
        .abilities
        .iter()
        .find(|(_, row)| row.r#type == kind && row.effect == effect)
    else {
        return Vec::new();
    };
    if public.ability_list.contains(&id) {
        return Vec::new();
    }
    public.ability_list.push(id);
    vec![Dropinfo {
        r#type: 43,
        id,
        number: 1,
    }]
}

pub(crate) fn record_finish(
    state: &mut PbIslandTech,
    id: u32,
    tech: &super::config::Technology,
    count: u32,
) {
    if count == 0 {
        return;
    }
    if tech.tech_repeat.first().copied().unwrap_or(0) == 0 {
        if !state.finish_list.contains(&id) {
            state.finish_list.push(id);
        }
    } else if let Some(entry) = state
        .repeat_finish_list
        .iter_mut()
        .find(|entry| entry.id == id)
    {
        entry.num = entry.num.saturating_add(count);
    } else {
        state
            .repeat_finish_list
            .push(PbRepeatFinish { id, num: count });
    }
}
macro_rules! handler {
    ($name:ident, $req:ty, $resp:ident, $body:expr) => {
        pub fn $name(ctx: &Ctx<'_>, commander: Commander, req: $req) -> Option<$resp> {
            Some(
                transaction(ctx, commander, |s, c, now| $body(s, c, now, req))?.unwrap_or_else(
                    |_| {
                        let mut response = $resp::default();
                        response.result = 1;
                        response
                    },
                ),
            )
        }
    };
}
handler!(harvest, Cs21511, Sc21512, |s, c, now, req: Cs21511| Some(
    Sc21512 {
        result: 0,
        drop_list: fields(s, c, now, req.build_id, &req.area_ids, true)?
    }
));
handler!(stop, Cs21516, Sc21517, |s, c, now, req: Cs21516| {
    fields(s, c, now, req.build_id, &req.slot_list, false)?;
    Some(Sc21517 { result: 0 })
});
handler!(unlock, Cs21520, Sc21521, |s, c, _now, req: Cs21520| {
    unlock_inner(s, c, req.tech_id)?;
    Some(Sc21521 { result: 0 })
});
handler!(finish, Cs21522, Sc21523, |s, c, _now, req: Cs21522| {
    finish_inner(s, c, req.tech_id)?;
    Some(Sc21523 {
        result: 0,
        drop_list: vec![],
    })
});

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn island_plant_harvest_stop_and_tech_flow() {
        let path = std::env::temp_dir().join(format!("shokaku-plant-tech-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(path.join("island_formula.json"), r#"{"1":{"workload":10,"stamina_cost":0,"production_limit":1,"unlock_type":77,"drop_display":[[2,3]]}}"#).unwrap();
        std::fs::write(path.join("island_technology_template.json"), r#"{"10":{"formula_id":1,"island_level":1,"auto_finish":0,"sys_unlock":[],"tech_repeat":[0,0]}}"#).unwrap();
        let c = IslandConfig::load(&path).unwrap();
        let mut s = crate::island::snapshot::initial(7, None);
        s.island.public_data.build_list.push(PbIslandBuild {
            id: 1,
            hand_list: vec![
                PbIslandHandArea {
                    id: 1,
                    state: 1,
                    formula_id: 1,
                    end_time: 10,
                    ..Default::default()
                },
                PbIslandHandArea {
                    id: 2,
                    state: 1,
                    formula_id: 1,
                    end_time: 20,
                    ..Default::default()
                },
            ],
            ..Default::default()
        });
        assert_eq!(fields(&mut s, &c, 10, 1, &[1], true).unwrap()[0].number, 3);
        fields(&mut s, &c, 10, 1, &[2], false).unwrap();
        assert!(
            s.island.public_data.build_list[0]
                .hand_list
                .iter()
                .all(|x| x.state == 0)
        );
        assert_eq!(s.island.private_data.as_ref().unwrap().item_list[0].num, 3);
        unlock_inner(&mut s, &c, 10).unwrap();
        finish_inner(&mut s, &c, 10).unwrap();
        assert!(s.island.public_data.ability_list.contains(&77));
        assert!(s.island.public_data.tech.finish_list.contains(&10));
        std::fs::remove_dir_all(path).unwrap();
    }
}
