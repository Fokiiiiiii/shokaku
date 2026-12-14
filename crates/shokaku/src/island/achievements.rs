use crate::network::router::{Commander, Ctx};
use crate::proto::*;

macro_rules! packet {
    ($name:ident, $request:ty, $response:ty, $id:expr) => {
        pub struct $name;
        impl crate::packet::Packet for $name {
            const REQUEST: u16 = $id;
            const RESPONSE: u16 = $id + 1;
            type Request = $request;
            type Response = $response;
        }
    };
}
packet!(AchievementAward, Cs21050, Sc21051, 21050);
packet!(AchievementUpdate, Cs21052, Sc21051, 21052);
const RUNTIME_TYPES: &[u32] = &[
    1, 3, 5, 6, 7, 8, 9, 10, 11, 12, 14, 15, 16, 25, 26, 27, 28, 30, 33, 36,
];

pub(crate) fn record_login(snapshot: &mut Sc21201, last_day: &mut Option<u32>, day: u32) {
    if last_day.is_some_and(|last| last >= day) {
        return;
    }
    let Some(private) = snapshot.island.private_data.as_mut() else {
        return;
    };
    let list = &mut private.achievement_sys.achieve_list;
    if let Some(event) = list
        .iter_mut()
        .find(|e| e.event_type == 13 && e.event_arg == 0)
    {
        event.value = event.value.saturating_add(1);
    } else {
        list.push(PbIslandAchievent {
            event_type: 13,
            event_arg: 0,
            value: 1,
        });
    }
    *last_day = Some(day);
}

pub fn update(ctx: &Ctx<'_>, commander: Commander, req: Option<Cs21052>) {
    let Some(req) = req else { return };
    let _ = crate::island::tasks::transaction(ctx, commander, |s, c, _, _| {
        let list = &mut s.island.private_data.as_mut()?.achievement_sys.achieve_list;
        for event in req.event_list {
            if event.event_type != 37
                || !c.achievements.values().any(|a| {
                    a.target_type == event.event_type && a.target_value1 == event.event_arg
                })
            {
                continue;
            }
            if let Some(existing) = list
                .iter_mut()
                .find(|e| e.event_type == event.event_type && e.event_arg == event.event_arg)
            {
                existing.value = existing.value.saturating_add(event.value);
            } else {
                list.push(event);
            }
        }
        Some(())
    });
}

pub fn award(ctx: &Ctx<'_>, commander: Commander, req: Cs21050) -> Option<Sc21051> {
    let result =
        crate::island::tasks::transaction_document(ctx, commander, |s, c, now, _, doc| {
            let private = s.island.private_data.as_mut()?;
            let mut drops = Vec::new();
            for id in req.id_list {
                let a = c.achievements.get(&id)?;
                if private.achievement_sys.finish_list.contains(&id) {
                    return None;
                }
                if a.target_type == 1 && s.island.public_data.level < a.target_num {
                    return None;
                }
                if !RUNTIME_TYPES.contains(&a.target_type)
                    && private
                        .achievement_sys
                        .achieve_list
                        .iter()
                        .find(|e| e.event_type == a.target_type && e.event_arg == a.target_value1)
                        .map_or(0, |e| e.value)
                        < a.target_num
                {
                    return None;
                }
                for &[kind, id, number] in &a.award {
                    match kind {
                        1 => {
                            let ledger = doc.inventory.get_or_insert_with(Default::default);
                            if ledger.current.is_some() {
                                *ledger = crate::inventory::ledger::Inventory::default()
                                    .grant(
                                        ledger,
                                        &[crate::inventory::ledger::Drop {
                                            kind: crate::inventory::ledger::DropKind::Resource,
                                            id,
                                            count: u64::from(number),
                                        }],
                                    )
                                    .ok()?;
                            } else {
                                ledger.deltas.push(crate::inventory::ledger::Delta {
                                    kind: crate::inventory::ledger::DropKind::Resource,
                                    id,
                                    amount: i64::from(number),
                                });
                            }
                        }
                        41 => {
                            if let Some(item) = private.item_list.iter_mut().find(|v| v.id == id) {
                                item.num += number;
                            } else {
                                private.item_list.push(PbIslandItem { id, num: number });
                            }
                        }
                        45 => {
                            if let Some(item) =
                                private.furniture_list.iter_mut().find(|v| v.id == id)
                            {
                                item.count += number;
                            } else {
                                private.furniture_list.push(PbFurniture {
                                    id,
                                    count: number,
                                    time: now,
                                });
                            }
                        }
                        44 => {
                            if !s.island.public_data.ship_sys.invite_list.contains(&id) {
                                s.island.public_data.ship_sys.invite_list.push(id);
                            }
                        }
                        43 => {
                            if !s.island.public_data.ability_list.contains(&id) {
                                s.island.public_data.ability_list.push(id);
                            }
                        }
                        _ => return None,
                    }
                    drops.push(Dropinfo {
                        r#type: kind,
                        id,
                        number,
                    });
                }
                private.achievement_sys.finish_list.push(id);
            }
            Some(drops)
        })?;
    Some(match result {
        Ok(drop_list) => Sc21051 {
            result: 0,
            drop_list,
        },
        Err(_) => Sc21051 {
            result: 1,
            drop_list: vec![],
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn island_login_counts_only_the_days_visited() {
        let mut snapshot = super::super::snapshot::initial(1, None);
        let mut last_day = None;
        for day in [100, 100, 500, 500, 400, 600] {
            record_login(&mut snapshot, &mut last_day, day);
        }
        assert_eq!(last_day, Some(600));
        assert_eq!(
            snapshot
                .island
                .private_data
                .unwrap()
                .achievement_sys
                .achieve_list,
            [PbIslandAchievent {
                event_type: 13,
                event_arg: 0,
                value: 3
            }]
        );
    }
}
