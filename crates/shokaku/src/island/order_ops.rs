use crate::island::config::IslandConfig;
use crate::network::router::{Commander, Ctx, Reply};
use crate::proto::*;
use prost::Message;

const SAIL_SECONDS: u32 = 1800;
const GOODS_COUNT: u32 = 1;
const FAVOR_INCREMENT: u32 = 20;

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
packet!(Ship, Cs21408, Sc21409, 21408);
packet!(Tendency, Cs21410, Sc21411, 21410);
packet!(Favor, Cs21412, Sc21413, 21412);
packet!(Firm, Cs21414, Sc21415, 21414);

pub(crate) fn transaction<T>(
    ctx: &Ctx<'_>,
    commander: Commander,
    f: impl FnOnce(&mut Sc21201, &IslandConfig, u32) -> Option<T>,
) -> Option<Result<T, crate::player::store::StoreError<()>>> {
    let fallback = IslandConfig::default();
    let config = ctx.gamedata.map_or(&fallback, |data| &data.island);
    ctx.player_state?.write(Some(commander.0), |doc| {
        let mut snapshot = match &doc.island {
            Some(saved) => Sc21201::decode(saved.snapshot.as_slice()).map_err(|_| ())?,
            None => crate::island::snapshot::initial(commander.0, ctx.gamedata),
        };
        super::buildings::refresh(&mut snapshot.island.public_data, config);
        let value = f(&mut snapshot, config, ctx.clock.unix_seconds()).ok_or(())?;
        super::buildings::refresh(&mut snapshot.island.public_data, config);
        let saved = crate::island::snapshot::IslandState {
            snapshot: snapshot.encode_to_vec(),
        };
        if !saved.valid(commander.0) {
            return Err(());
        }
        doc.island = Some(saved);
        Ok(value)
    })
}

fn add(items: &mut Vec<PbIslandItem>, id: u32, num: u32) {
    if num == 0 {
        return;
    }
    if let Some(item) = items.iter_mut().find(|x| x.id == id) {
        item.num += num;
    } else {
        items.push(PbIslandItem { id, num });
    }
}

fn pay(items: &mut Vec<PbIslandItem>, costs: &[PbIslandItem]) -> Option<()> {
    for cost in costs {
        let item = items.iter_mut().find(|x| x.id == cost.id)?;
        item.num = item.num.checked_sub(cost.num)?;
    }
    items.retain(|item| item.num > 0);
    Some(())
}

pub(crate) fn make_ship(
    config: &IslandConfig,
    id: u32,
    finish_num: u32,
    auto_time: u32,
    finished: &[u32],
    random: &mut impl FnMut() -> u32,
) -> Option<PbIslandOrderShipSlot> {
    let goods: Vec<u32> = config
        .items
        .iter()
        .filter(|(id, item)| {
            **id < 3000
                && item.r#type == 1
                && item.order_price > 0
                && (item.tech_id == 0 || finished.contains(&item.tech_id))
        })
        .map(|(id, _)| *id)
        .collect();
    if goods.is_empty() {
        return None;
    }
    let cost = goods[random() as usize % goods.len()];
    let reward = goods[random() as usize % goods.len()];
    Some(PbIslandOrderShipSlot {
        id,
        state: 1,
        load_time: SAIL_SECONDS,
        get_time: 0,
        cost: vec![PbIslandOrderShipLoad {
            id: cost,
            num: GOODS_COUNT,
            state: 0,
        }],
        reward: vec![PbIslandItem {
            id: reward,
            num: GOODS_COUNT,
        }],
        finish_num,
        auto_time,
    })
}

fn ship_op(
    s: &mut Sc21201,
    c: &IslandConfig,
    now: u32,
    req: &Cs21408,
    random: &mut impl FnMut() -> u32,
) -> Option<(
    PbIslandOrderShipSlot,
    Vec<Dropinfo>,
    Vec<PbShipOrderAppoint>,
)> {
    let config = c.order_slots.get(&req.ship_slot_id)?;
    if config.r#type != 3 {
        return None;
    }
    let private = s.island.private_data.as_mut()?;
    let orders = &mut private.order_system;
    let index = orders
        .ship_slot_list
        .iter()
        .position(|x| x.id == req.ship_slot_id);
    let mut drops = Vec::new();
    let slot = match req.r#type {
        1 => {
            if index.is_some()
                || !s.island.public_data.ability_list.iter().any(|id| {
                    c.abilities
                        .get(id)
                        .is_some_and(|a| a.r#type == 8 && a.effect == req.ship_slot_id)
                })
            {
                return None;
            }
            let slot = make_ship(
                c,
                req.ship_slot_id,
                0,
                0,
                &s.island.public_data.tech.finish_list,
                random,
            )?;
            let costs: Vec<_> = config
                .unlock_cost
                .iter()
                .filter(|x| x[1] > 0)
                .map(|x| PbIslandItem {
                    id: x[0],
                    num: x[1],
                })
                .collect();
            pay(&mut private.item_list, &costs)?;
            orders.ship_slot_list.push(slot.clone());
            if orders.appoint_list.is_empty() {
                for id in 1..=c.number("island_shiporder_list_quantity").unwrap_or(6) {
                    let offer = make_ship(
                        c,
                        req.ship_slot_id,
                        0,
                        0,
                        &s.island.public_data.tech.finish_list,
                        random,
                    )?;
                    orders.appoint_list.push(PbShipOrderAppoint {
                        id,
                        view_time: now,
                        cost: offer
                            .cost
                            .iter()
                            .map(|x| PbIslandItem {
                                id: x.id,
                                num: x.num,
                            })
                            .collect(),
                        reward: offer.reward,
                    });
                }
            }
            slot
        }
        2 => {
            let index = index?;
            let old = &orders.ship_slot_list[index];
            if old.state != 2 || old.get_time > now {
                return None;
            }
            for item in &old.reward {
                add(&mut private.item_list, item.id, item.num);
                drops.push(Dropinfo {
                    r#type: 41,
                    id: item.id,
                    number: item.num,
                });
            }
            let next = make_ship(
                c,
                old.id,
                old.finish_num,
                old.auto_time,
                &s.island.public_data.tech.finish_list,
                random,
            )?;
            orders.ship_slot_list[index] = next.clone();
            next
        }
        _ => return None,
    };
    Some((slot, drops, orders.appoint_list.clone()))
}

pub fn ship(ctx: &Ctx<'_>, commander: Commander, req: Cs21408) -> Option<Sc21409> {
    let result = transaction(ctx, commander, |s, c, now| {
        let mut random = || {
            let mut bytes = [0; 4];
            let _ = getrandom::fill(&mut bytes);
            u32::from_ne_bytes(bytes)
        };
        ship_op(s, c, now, &req, &mut random)
    })?;
    Some(match result {
        Ok((slot, drop_list, appoint_list)) => Sc21409 {
            result: 0,
            slot,
            drop_list,
            appoint_list,
        },
        Err(_) => Sc21409 {
            result: 1,
            slot: PbIslandOrderShipSlot {
                id: req.ship_slot_id,
                ..Default::default()
            },
            drop_list: vec![],
            appoint_list: vec![],
        },
    })
}

pub fn tendency(ctx: &Ctx<'_>, commander: Commander, req: Cs21410) -> Option<Sc21411> {
    let result = transaction(ctx, commander, |s, _, _| {
        if req.r#type > 2 {
            return None;
        }
        s.island.private_data.as_mut()?.order_system.daily_select = req.r#type;
        Some(())
    })?;
    Some(Sc21411 {
        result: u32::from(result.is_err()),
    })
}

fn claim(s: &mut Sc21201, c: &IslandConfig, lv: u32) -> Option<Vec<Dropinfo>> {
    let award = c.order_favors.get(&lv)?;
    let target: u32 = c.order_favors.range(..=lv).map(|(_, row)| row.exp).sum();
    let private = s.island.private_data.as_mut()?;
    if private.order_system.favor < target || private.order_system.get_favor.contains(&lv) {
        return None;
    }
    let mut drops = Vec::new();
    for &[kind, id, number] in &award.award_display {
        if kind != 41 {
            return None;
        }
        add(&mut private.item_list, id, number);
        drops.push(Dropinfo {
            r#type: kind,
            id,
            number,
        });
    }
    private.order_system.get_favor.push(lv);
    Some(drops)
}

pub fn favor(ctx: &Ctx<'_>, commander: Commander, req: Cs21412) -> Option<Sc21413> {
    let result = super::order_submit::transaction(ctx, commander, |s, c, _| claim(s, c, req.lv))?;
    Some(match result {
        Ok(drop_list) => Sc21413 {
            result: 0,
            drop_list,
        },
        Err(_) => Sc21413 {
            result: 1,
            drop_list: vec![],
        },
    })
}

fn submit(
    s: &mut Sc21201,
    c: &IslandConfig,
    now: u32,
    id: u32,
) -> Option<(Vec<Dropinfo>, Option<PbIslandOrderSlot>)> {
    let config = c.firm_orders.get(&id)?;
    let private = s.island.private_data.as_mut()?;
    let index = private
        .order_system
        .slot_list
        .iter()
        .position(|x| x.id == id && x.r#type == 4 && x.start_time <= now)?;
    let slot = private.order_system.slot_list[index].clone();
    let costs: Vec<_> = config
        .request
        .iter()
        .map(|x| PbIslandItem {
            id: x[0],
            num: x[1],
        })
        .collect();
    pay(&mut private.item_list, &costs)?;
    add(&mut private.item_list, 1, config.award[1]);
    s.island.public_data.exp += config.award[0];
    private.season.pt += config.season_pt_num;
    let orders = &mut private.order_system;
    orders.slot_list.remove(index);
    let mut next_slot = None;
    if config.r#type == 3 {
        if let Some(next) = c
            .firm_orders
            .get(&config.next_order)
            .filter(|_| config.next_order != 0)
        {
            let next_order = PbIslandOrderSlot {
                id: config.next_order,
                dialog_id: config.next_order,
                start_time: now,
                submit_time: now,
                cost: next
                    .request
                    .iter()
                    .map(|x| PbIslandItem {
                        id: x[0],
                        num: x[1],
                    })
                    .collect(),
                ..slot
            };
            orders.slot_list.push(next_order.clone());
            next_slot = Some(next_order);
        } else {
            if !orders
                .act_group
                .iter()
                .any(|g| g.act_id == config.activity_id)
            {
                orders.act_group.push(PbFinishActGroup {
                    act_id: config.activity_id,
                    groups: vec![],
                });
            }
            let group = orders
                .act_group
                .iter_mut()
                .find(|g| g.act_id == config.activity_id)?;
            if !group.groups.contains(&config.group_id) {
                group.groups.push(config.group_id);
            }
        }
    } else {
        orders.favor += c.number("order_favor").unwrap_or(FAVOR_INCREMENT);
    }
    let mut drops = vec![Dropinfo {
        r#type: 41,
        id: 1,
        number: config.award[1],
    }];
    if config.season_pt_num > 0 {
        drops.push(Dropinfo {
            r#type: 9000,
            id: 0,
            number: config.season_pt_num,
        });
    }
    Some((drops, next_slot))
}

pub(crate) fn refresh_firm(s: &mut Sc21201, c: &IslandConfig, now: u32, region: &str) {
    let Some(private) = s.island.private_data.as_mut() else {
        return;
    };
    let orders = &mut private.order_system;
    let anchor = super::shop::anchor(region);
    let window = |id| c.firm_order_activities.get(&id)?.window(now, anchor);
    let finished = |row: &super::config::FirmOrder| {
        orders
            .act_group
            .iter()
            .any(|group| group.act_id == row.activity_id && group.groups.contains(&row.group_id))
    };
    orders.slot_list.retain(|slot| {
        slot.r#type != 4
            || c.firm_orders.get(&slot.id).is_none_or(|row| {
                row.r#type != 3
                    || (!finished(row)
                        && (!c.firm_order_activities.contains_key(&row.activity_id)
                            || window(row.activity_id).is_some()))
            })
    });
    for (&id, row) in &c.firm_orders {
        if row.r#type != 3 || row.is_head != 1 || finished(row) {
            continue;
        }
        if window(row.activity_id).is_none() {
            continue;
        }
        if orders.slot_list.iter().any(|slot| {
            slot.id == id
                || (slot.r#type == 4
                    && c.firm_orders.get(&slot.id).is_some_and(|current| {
                        current.activity_id == row.activity_id && current.group_id == row.group_id
                    }))
        }) {
            continue;
        }
        orders.slot_list.push(PbIslandOrderSlot {
            id,
            r#type: 4,
            dialog_id: id,
            start_time: now,
            submit_time: now,
            cost: row
                .request
                .iter()
                .map(|&[id, num]| PbIslandItem { id, num })
                .collect(),
            ..Default::default()
        });
    }
}

pub fn firm(ctx: &Ctx<'_>, commander: Commander, req: Cs21414) -> Option<Reply<Sc21415>> {
    let result = super::order_submit::transaction(ctx, commander, |s, c, now| {
        submit(s, c, now, req.order_id)
    })?;
    Some(match result {
        Ok((drop_list, next)) => {
            let reply = Reply::from(Sc21415 {
                result: 0,
                drop_list,
            });
            if let Some(order_info) = next {
                reply.with_push(
                    21407,
                    &Sc21407 {
                        island_id: commander.0,
                        order_info,
                    },
                )
            } else {
                reply
            }
        }
        Err(_) => Reply::from(Sc21415 {
            result: 1,
            drop_list: vec![],
        }),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "needs SHOKAKU_TEST_GAMEDATA"]
    fn firm_order_sync_starts_active_groups_and_preserves_progress() {
        let path =
            std::env::var_os("SHOKAKU_TEST_GAMEDATA").expect("SHOKAKU_TEST_GAMEDATA is not set");
        let data = crate::player::gamedata::GameData::load(std::path::Path::new(&path)).unwrap();
        let c = &data.island;
        let mut s = super::super::snapshot::initial(1, Some(&data));
        let now = 1_795_888_800;
        refresh_firm(&mut s, c, now, "JP");
        let private = s.island.private_data.as_mut().unwrap();
        let slots = &private.order_system.slot_list;
        assert_eq!(slots.iter().map(|row| row.id).collect::<Vec<_>>(), [100061]);
        assert_eq!((slots[0].r#type, slots[0].submit_time), (4, now));
        assert_eq!(slots[0].cost, [PbIslandItem { id: 4043, num: 4 }]);
        private.item_list.extend(
            c.firm_orders[&100061]
                .request
                .iter()
                .map(|&[id, num]| PbIslandItem { id, num }),
        );
        let (_, next) = submit(&mut s, c, now, 100061).unwrap();
        assert_eq!(next.unwrap().id, 100062);
        refresh_firm(&mut s, c, now + 1, "JP");
        let orders = &mut s.island.private_data.as_mut().unwrap().order_system;
        assert_eq!(
            orders
                .slot_list
                .iter()
                .map(|row| row.id)
                .collect::<Vec<_>>(),
            [100062]
        );
        orders.act_group.push(PbFinishActGroup {
            act_id: 990028,
            groups: vec![990028],
        });
        refresh_firm(&mut s, c, now + 2, "JP");
        assert!(
            s.island
                .private_data
                .unwrap()
                .order_system
                .slot_list
                .is_empty()
        );
    }

    #[test]
    fn island_order_operations_complete_and_persist_in_snapshot() {
        let path = std::env::temp_dir().join(format!("shokaku-order-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(
            path.join("island_order_list.json"),
            r#"{"301":{"type":3,"unlock_level":1,"unlock_cost":[]}}"#,
        )
        .unwrap();
        std::fs::write(path.join("island_item_data_template.json"), r#"{"10":{"type":1,"group_max":999,"rarity":1,"order_price":5},"11":{"type":1,"group_max":999,"rarity":1,"order_price":10}}"#).unwrap();
        std::fs::write(
            path.join("island_order_favor.json"),
            r#"{"1":{"exp":0,"award_display":[[41,1,2000]]}}"#,
        )
        .unwrap();
        std::fs::write(path.join("island_order.json"), r#"{"2":{"type":1,"activity_id":0,"group_id":0,"next_order":0,"season_pt_num":0,"request":[[10,1]],"award":[50,200]}}"#).unwrap();
        std::fs::write(
            path.join("island_ability_template.json"),
            r#"{"77":{"type":8,"effect":301}}"#,
        )
        .unwrap();
        let config = IslandConfig::load(&path).unwrap();
        let mut snapshot = crate::island::snapshot::initial(7, None);
        snapshot.island.public_data.ability_list.push(77);
        let req = Cs21408 {
            r#type: 1,
            ship_slot_id: 301,
        };
        let mut sequence = 0;
        let mut random = || {
            let value = sequence;
            sequence += 1;
            value
        };
        let (slot, _, appoint) = ship_op(&mut snapshot, &config, 100, &req, &mut random).unwrap();
        assert_eq!((slot.state, slot.cost[0].id, appoint.len()), (1, 10, 6));
        let orders = &mut snapshot.island.private_data.as_mut().unwrap().order_system;
        orders.daily_select = 2;
        orders.ship_slot_list[0].state = 2;
        orders.ship_slot_list[0].get_time = 100;
        let (_, drops, _) = ship_op(
            &mut snapshot,
            &config,
            100,
            &Cs21408 { r#type: 2, ..req },
            &mut random,
        )
        .unwrap();
        assert_eq!(drops[0].id, 11);
        assert_eq!(claim(&mut snapshot, &config, 1).unwrap()[0].number, 2000);
        assert!(claim(&mut snapshot, &config, 1).is_none());
        let private = snapshot.island.private_data.as_mut().unwrap();
        add(&mut private.item_list, 10, 1);
        private.order_system.slot_list.push(PbIslandOrderSlot {
            id: 2,
            r#type: 4,
            ..Default::default()
        });
        assert_eq!(
            submit(&mut snapshot, &config, 100, 2).unwrap().0[0].number,
            200
        );
        let restored = Sc21201::decode(snapshot.encode_to_vec().as_slice()).unwrap();
        let private = restored.island.private_data.unwrap();
        assert_eq!(private.order_system.daily_select, 2);
        assert_eq!(private.order_system.favor, 20);
        assert!(private.order_system.slot_list.is_empty());
        assert_eq!(restored.island.public_data.exp, 50);
        std::fs::remove_dir_all(path).unwrap();
    }
}
