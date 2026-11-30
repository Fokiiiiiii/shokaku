use crate::island::config::IslandConfig;
use crate::island::order_ops::{make_ship, transaction};
use crate::network::router::{Commander, Ctx};
use crate::proto::*;

const REFRESH_SECONDS: u32 = 14400;
const BASE_EFFICIENCY: u32 = 10;
const WORKER_ID: u32 = 1;
const WORKER_POWER: u32 = 100;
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
packet!(Ticket, Cs21427, Sc21428, 21427);
packet!(Refresh, Cs21429, Sc21430, 21429);
packet!(Exchange, Cs21431, Sc21432, 21431);
packet!(Start, Cs21501, Sc21502, 21501);

fn speed(s: &mut Sc21201, c: &IslandConfig, now: u32, req: &Cs21427) -> Option<Vec<u32>> {
    let private = s.island.private_data.as_mut()?;
    if req.tickets.is_empty() {
        return None;
    }
    let mut seconds = 0u32;
    for ticket in &req.tickets {
        if ticket.num == 0 || (ticket.key.end_time != 0 && ticket.key.end_time <= now) {
            return None;
        }
        let owned = private
            .speed_tickets
            .iter_mut()
            .find(|t| t.key == ticket.key)?;
        owned.num = owned.num.checked_sub(ticket.num)?;
        seconds = seconds.saturating_add(
            c.task_tickets
                .get(&ticket.key.speed_id)?
                .speedup_time
                .saturating_mul(ticket.num),
        );
    }
    private.speed_tickets.retain(|t| t.num > 0);
    let public = &mut s.island.public_data;
    let appoint = public
        .build_list
        .iter_mut()
        .flat_map(|b| &mut b.ship_appoint_list)
        .find(|a| a.id == req.area_id)?;
    if appoint
        .start_time
        .saturating_add(appoint.cost_time_list.iter().sum::<u32>())
        <= now
    {
        return None;
    }
    let mut remaining = seconds;
    let mut start = appoint.start_time;
    for duration in &mut appoint.cost_time_list {
        let original = *duration;
        let elapsed = now.saturating_sub(start).min(original);
        let cut = remaining.min(original - elapsed);
        *duration -= cut;
        remaining -= cut;
        start = start.saturating_add(original);
    }
    appoint.speed_time = appoint.speed_time.saturating_add(seconds);
    let end = appoint
        .start_time
        .saturating_add(appoint.cost_time_list.iter().sum::<u32>());
    if let Some(ship) = public
        .ship_sys
        .ship_list
        .iter_mut()
        .find(|x| x.id == appoint.ship_id)
    {
        ship.recover_time = end;
    }
    Some(appoint.cost_time_list.clone())
}
pub fn ticket(ctx: &Ctx<'_>, commander: Commander, req: Cs21427) -> Option<Sc21428> {
    Some(
        match transaction(ctx, commander, |s, c, n| speed(s, c, n, &req))? {
            Ok(time_list) => Sc21428 {
                result: 0,
                time_list,
            },
            Err(_) => Sc21428 {
                result: 1,
                time_list: vec![],
            },
        },
    )
}
fn offer(
    c: &IslandConfig,
    now: u32,
    id: u32,
    finished: &[u32],
    random: &mut impl FnMut() -> u32,
) -> Option<PbShipOrderAppoint> {
    let slot = make_ship(c, 0, 0, 0, finished, random)?;
    Some(PbShipOrderAppoint {
        id,
        view_time: now,
        cost: slot
            .cost
            .into_iter()
            .map(|x| PbIslandItem {
                id: x.id,
                num: x.num,
            })
            .collect(),
        reward: slot.reward,
    })
}
fn random() -> u32 {
    let mut bytes = [0; 4];
    let _ = getrandom::fill(&mut bytes);
    u32::from_ne_bytes(bytes)
}
fn reset(
    s: &mut Sc21201,
    c: &IslandConfig,
    now: u32,
    req: &Cs21429,
    rng: &mut impl FnMut() -> u32,
) -> Option<(u32, Vec<PbShipOrderAppoint>)> {
    if req.slot_id != 0 {
        return None;
    }
    let finished = &s.island.public_data.tech.finish_list;
    let orders = &mut s.island.private_data.as_mut()?.order_system;
    if orders.ship_refresh > now || orders.ship_slot_list.is_empty() {
        return None;
    }
    let mut entries = Vec::new();
    for id in 1..=c.number("island_shiporder_list_quantity").unwrap_or(6) {
        entries.push(offer(c, now, id, finished, rng)?);
    }
    orders.appoint_list = entries.clone();
    orders.ship_refresh = now.saturating_add(
        c.number("island_shiporder_refresh_cd")
            .unwrap_or(REFRESH_SECONDS),
    );
    Some((orders.ship_refresh, entries))
}
pub fn refresh(ctx: &Ctx<'_>, commander: Commander, req: Cs21429) -> Option<Sc21430> {
    if req.slot_id != 0 {
        let result = transaction(ctx, commander, |s, c, now| {
            let finished = &s.island.public_data.tech.finish_list;
            let slot = s
                .island
                .private_data
                .as_mut()?
                .order_system
                .ship_slot_list
                .iter_mut()
                .find(|slot| {
                    slot.id == req.slot_id
                        && slot.state == 1
                        && slot.get_time <= now
                        && slot.cost.iter().all(|item| item.state == 0)
                })?;
            *slot = make_ship(
                c,
                slot.id,
                slot.finish_num,
                slot.auto_time,
                finished,
                &mut random,
            )?;
            Some(slot.clone())
        })?;
        return Some(match result {
            Ok(slot) => Sc21430 {
                slot: Some(slot),
                ..Default::default()
            },
            Err(_) => Sc21430 {
                result: 1,
                ..Default::default()
            },
        });
    }
    Some(
        match transaction(ctx, commander, |s, c, n| reset(s, c, n, &req, &mut random))? {
            Ok((next_time, appoint_list)) => Sc21430 {
                result: 0,
                next_time,
                appoint_list,
                slot: None,
            },
            Err(_) => Sc21430 {
                result: 1,
                next_time: 0,
                appoint_list: vec![],
                slot: None,
            },
        },
    )
}
fn swap(
    s: &mut Sc21201,
    c: &IslandConfig,
    now: u32,
    req: &Cs21431,
    rng: &mut impl FnMut() -> u32,
) -> Option<PbShipOrderAppoint> {
    let finished = &s.island.public_data.tech.finish_list;
    let orders = &mut s.island.private_data.as_mut()?.order_system;
    let index = orders
        .appoint_list
        .iter()
        .position(|a| a.id == req.appoint_id && a.view_time <= now)?;
    let selected = &orders.appoint_list[index];
    let slot = orders
        .ship_slot_list
        .iter_mut()
        .find(|x| x.id == req.slot_id && x.state == 1)?;
    if slot.cost.iter().any(|x| x.state == 1) {
        slot.finish_num += 1;
    }
    slot.cost = selected
        .cost
        .iter()
        .map(|x| PbIslandOrderShipLoad {
            id: x.id,
            num: x.num,
            state: 0,
        })
        .collect();
    slot.reward = selected.reward.clone();
    let next = offer(c, now, req.appoint_id, finished, rng)?;
    orders.appoint_list[index] = next.clone();
    Some(next)
}
pub fn exchange(ctx: &Ctx<'_>, commander: Commander, req: Cs21431) -> Option<Sc21432> {
    Some(
        match transaction(ctx, commander, |s, c, n| swap(s, c, n, &req, &mut random))? {
            Ok(appoint) => Sc21432 { result: 0, appoint },
            Err(_) => Sc21432 {
                result: 1,
                appoint: PbShipOrderAppoint::default(),
            },
        },
    )
}
fn activity_contains(value: &serde_json::Value, formula: u32) -> bool {
    match value {
        serde_json::Value::Object(entries) => entries
            .values()
            .any(|entry| activity_contains(entry, formula)),
        serde_json::Value::Array(entries) => entries
            .iter()
            .any(|entry| activity_contains(entry, formula)),
        serde_json::Value::Number(number) => number.as_u64() == Some(u64::from(formula)),
        _ => false,
    }
}
fn begin(
    s: &mut Sc21201,
    c: &IslandConfig,
    now: u32,
    req: &Cs21501,
) -> Option<(u32, PbIslandShipAppoint)> {
    let slot = c.production_slots.get(&req.area_id)?;
    let formula = c.formulas.get(&req.formula_id)?;
    if slot.place != req.build_id
        || !(slot.formula.contains(&req.formula_id)
            || activity_contains(&slot.activity_formula, req.formula_id))
        || req.num == 0
        || req.num > formula.production_limit.max(1)
    {
        return None;
    }
    let public = &mut s.island.public_data;
    if req.build_id == super::buildings::TECHNOLOGY_SITE {
        let (&id, tech) = c
            .technologies
            .iter()
            .find(|(_, tech)| tech.formula_id == req.formula_id)?;
        let ability = u32::try_from(formula.unlock_type).ok()?;
        if (ability != 0 && !public.ability_list.contains(&ability))
            || public.tech.finish_list.contains(&id)
        {
            return None;
        }
        let completed = public
            .tech
            .repeat_finish_list
            .iter()
            .find(|row| row.id == id)
            .map_or(0, |row| row.num);
        let pending = public
            .build_list
            .iter()
            .filter(|b| b.id == req.build_id)
            .flat_map(|b| {
                b.ship_appoint_list
                    .iter()
                    .filter(|a| a.formula_id == req.formula_id)
                    .map(|a| a.cost_time_list.len() as u32)
                    .chain(
                        b.award_list
                            .iter()
                            .filter(|a| a.formula_id == req.formula_id)
                            .flat_map(|a| a.formula_drop_list.iter().map(|d| d.num)),
                    )
            })
            .fold(0u32, u32::saturating_add);
        let max = if tech.tech_repeat.first().copied().unwrap_or(0) == 0 {
            1
        } else {
            tech.tech_repeat.get(1).copied().unwrap_or(0)
        };
        if max != 0 && completed.saturating_add(pending).saturating_add(req.num) > max {
            return None;
        }
    }
    let build = public
        .build_list
        .iter_mut()
        .find(|b| b.id == req.build_id)?;
    if !build.appoint_list.iter().any(|a| a.id == req.area_id)
        || build.ship_appoint_list.iter().any(|a| a.id == req.area_id)
        || build.award_list.iter().any(|a| a.id == req.area_id)
        || build
            .hand_list
            .iter()
            .any(|a| a.id == req.area_id && a.state != 0)
    {
        return None;
    }
    let ship = public
        .ship_sys
        .ship_list
        .iter_mut()
        .find(|x| x.id == req.ship_id && x.work_place.r#type == 0);
    if req.ship_id != WORKER_ID && ship.is_none() {
        return None;
    }
    let mut extra = c.ranch_extra(
        build
            .appoint_list
            .iter()
            .find(|area| area.id == req.area_id)?,
    );
    let power = if req.ship_id == WORKER_ID {
        WORKER_POWER
    } else {
        ship.as_ref()?.power.checked_sub(
            c.delegation_power(ship.as_ref()?, req.build_id, formula.stamina_cost)
                .checked_mul(req.num)?,
        )?
    };
    let items = &mut s.island.private_data.as_mut()?.item_list;
    for [id, num] in &formula.commission_cost {
        let item = items.iter_mut().find(|x| x.id == *id)?;
        item.num = item
            .num
            .checked_sub(num.checked_add(extra.cost_extra)?.checked_mul(req.num)?)?;
    }
    items.retain(|x| x.num > 0);
    let duration = formula.workload
        / c.number("base_efficiency")
            .unwrap_or(BASE_EFFICIENCY)
            .max(1);
    extra.num = 1;
    let times_extra = if extra.main_extra != 0 || extra.cost_extra != 0 {
        vec![extra; req.num as usize]
    } else {
        Vec::new()
    };
    let appoint = PbIslandShipAppoint {
        id: req.area_id,
        ship_id: req.ship_id,
        max_times: req.num,
        formula_id: req.formula_id,
        start_time: now,
        cost_time_list: vec![duration; req.num as usize],
        times_extra,
        ..Default::default()
    };
    if let Some(ship) = ship.filter(|_| req.ship_id != WORKER_ID) {
        ship.power = power;
        ship.recover_time = now.saturating_add(duration.saturating_mul(req.num));
        ship.work_place = PbShipWorkPlace {
            r#type: if req.build_id == 702 { 1 } else { 2 },
            place: req.build_id,
        };
    }
    build.ship_appoint_list.push(appoint.clone());
    Some((power, appoint))
}
pub fn start(ctx: &Ctx<'_>, commander: Commander, req: Cs21501) -> Option<Sc21502> {
    Some(
        match transaction(ctx, commander, |s, c, n| begin(s, c, n, &req))? {
            Ok((ship_power, ship_appoint)) => Sc21502 {
                result: 0,
                ship_power,
                ship_appoint,
            },
            Err(_) => Sc21502 {
                result: 1,
                ship_power: 0,
                ship_appoint: PbIslandShipAppoint::default(),
            },
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use prost::Message;

    #[test]
    fn island_delegation_start_speed_and_ship_order_exchange() {
        let path = std::env::temp_dir().join(format!("shokaku-delegation-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        for (name, data) in [
            (
                "island_production_slot",
                r#"{"1001":{"place":101,"formula":[101001],"activity_formula":[]}}"#,
            ),
            (
                "island_formula",
                r#"{"101001":{"workload":1000,"stamina_cost":2,"production_limit":12,"commission_cost":[[10,2]]}}"#,
            ),
            (
                "island_speedup_ticket",
                r#"{"1":{"expiration_type":0,"duration":0,"expiration_time":[],"speedup_time":50}}"#,
            ),
            (
                "island_item_data_template",
                r#"{"10":{"type":1,"group_max":999,"rarity":1,"order_price":100}}"#,
            ),
        ] {
            std::fs::write(path.join(format!("{name}.json")), data).unwrap();
        }
        let c = IslandConfig::load(&path).unwrap();
        let mut s = crate::island::snapshot::initial(7, None);
        s.island.public_data.build_list.push(PbIslandBuild {
            id: 101,
            appoint_list: vec![PbIslandAppointArea {
                id: 1001,
                ..Default::default()
            }],
            ..Default::default()
        });
        let private = s.island.private_data.as_mut().unwrap();
        private.item_list.push(PbIslandItem { id: 10, num: 10 });
        private.speed_tickets.push(PbSpeedupTicket {
            key: PbSpeedupKey {
                speed_id: 1,
                end_time: 0,
            },
            num: 1,
        });
        private
            .order_system
            .ship_slot_list
            .push(PbIslandOrderShipSlot {
                id: 301,
                state: 1,
                ..Default::default()
            });
        let (_, appoint) = begin(
            &mut s,
            &c,
            100,
            &Cs21501 {
                build_id: 101,
                area_id: 1001,
                ship_id: 1,
                formula_id: 101001,
                num: 2,
            },
        )
        .unwrap();
        assert_eq!(appoint.cost_time_list, vec![100, 100]);
        let tickets = vec![PbSpeedupTicket {
            key: PbSpeedupKey {
                speed_id: 1,
                end_time: 0,
            },
            num: 1,
        }];
        assert_eq!(
            speed(
                &mut s,
                &c,
                120,
                &Cs21427 {
                    area_id: 1001,
                    tickets
                }
            )
            .unwrap(),
            vec![50, 100]
        );
        let mut rng = || 0;
        let (_, offers) = reset(&mut s, &c, 120, &Cs21429 { slot_id: 0 }, &mut rng).unwrap();
        assert_eq!(offers.len(), 6);
        let new = swap(
            &mut s,
            &c,
            120,
            &Cs21431 {
                slot_id: 301,
                appoint_id: 1,
            },
            &mut rng,
        )
        .unwrap();
        assert_eq!(new.id, 1);
        let restored = Sc21201::decode(s.encode_to_vec().as_slice()).unwrap();
        assert_eq!(
            restored.island.public_data.build_list[0].ship_appoint_list[0].cost_time_list,
            vec![50, 100]
        );
        assert_eq!(restored.island.private_data.unwrap().item_list[0].num, 6);
        std::fs::remove_dir_all(path).unwrap();
    }
}
