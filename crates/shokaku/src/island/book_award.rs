use crate::network::router::{Commander, Ctx};
use crate::proto::*;
use prost::Message;

pub struct Award;
impl crate::packet::Packet for Award {
    const REQUEST: u16 = 21347;
    const RESPONSE: u16 = 21348;
    type Request = Cs21347;
    type Response = Sc21348;
}

fn claim_award(
    snapshot: &mut Sc21201,
    config: &crate::island::config::IslandConfig,
    id: u32,
    now: u32,
) -> Option<Dropinfo> {
    let reward = config.book_rewards.get(&id)?;
    let private = snapshot.island.private_data.as_mut()?;
    let book = &private.view_book;
    if book.book_awards.contains(&id) {
        return None;
    }
    let points: u32 = book
        .book_collects
        .iter()
        .filter(|c| {
            book.book_list.contains(&c.id)
                && config
                    .book
                    .get(&c.id)
                    .is_some_and(|e| e.r#type == reward.r#type)
        })
        .map(|c| {
            c.base
                + c.lv_list
                    .iter()
                    .chain(&c.star_list)
                    .map(|v| v.value)
                    .sum::<u32>()
        })
        .sum();
    if points < reward.need_exp {
        return None;
    }
    let [kind, item_id, number] = reward.award_display;
    match kind {
        1 | 2 => (),
        41 => {
            if let Some(item) = private.item_list.iter_mut().find(|v| v.id == item_id) {
                item.num = item.num.checked_add(number)?;
            } else {
                private.item_list.push(PbIslandItem {
                    id: item_id,
                    num: number,
                });
            }
        }
        45 => {
            if let Some(item) = private.furniture_list.iter_mut().find(|v| v.id == item_id) {
                item.count = item.count.checked_add(number)?;
            } else {
                private.furniture_list.push(PbFurniture {
                    id: item_id,
                    count: number,
                    time: now,
                });
            }
        }
        46 => {
            if config.dresses.get(&item_id)?.belongto == 1 {
                if !private.user_dress.had_dress.iter().any(|v| v.id == item_id) {
                    private.user_dress.had_dress.push(PbIslandDressUser {
                        id: item_id,
                        state: 0,
                        color: 0,
                        color_list: vec![],
                    });
                }
            } else if let Some(item) = snapshot
                .island
                .public_data
                .ship_sys
                .had_dress
                .iter_mut()
                .find(|v| v.id == item_id)
            {
                item.num = item.num.checked_add(number)?;
            } else {
                snapshot
                    .island
                    .public_data
                    .ship_sys
                    .had_dress
                    .push(PbIslandDressNum {
                        id: item_id,
                        num: number,
                        read: 0,
                        time: now,
                    });
            }
        }
        51 => {
            if !private.action_list.contains(&item_id) {
                private.action_list.push(item_id);
            }
        }
        _ => return None,
    }
    private.view_book.book_awards.push(id);
    Some(Dropinfo {
        r#type: kind,
        id: item_id,
        number,
    })
}

pub fn award(ctx: &Ctx<'_>, commander: Commander, req: Cs21347) -> Option<Sc21348> {
    let config = &ctx.gamedata?.island;
    let login = ctx.snapshot?;
    let inventory = crate::inventory::ledger::Inventory::from_login(
        login.payload(11003)?,
        login.payload(15001)?,
    )?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut snapshot = match &doc.island {
            Some(saved) => Sc21201::decode(saved.snapshot.as_slice()).map_err(|_| ())?,
            None => crate::island::snapshot::initial(commander.0, ctx.gamedata),
        };
        let drop = claim_award(&mut snapshot, config, req.lv, ctx.clock.unix_seconds()).ok_or(())?;
        if matches!(drop.r#type, 1 | 2) {
            doc.inventory = Some(
                inventory
                    .grant(
                        &doc.inventory.clone().unwrap_or_default(),
                        &[crate::inventory::ledger::Drop {
                            kind: crate::inventory::ledger::DropKind::from_lua(drop.r#type),
                            id: drop.id,
                            count: u64::from(drop.number),
                        }],
                    )
                    .map_err(|_| ())?,
            );
        }
        let saved = crate::island::snapshot::IslandState {
            snapshot: snapshot.encode_to_vec(),
        };
        if !saved.valid(commander.0) {
            return Err(());
        }
        doc.island = Some(saved);
        Ok(drop)
    })?;
    Some(match result {
        Ok(drop) => Sc21348 {
            result: 0,
            drop_list: vec![drop],
        },
        Err(_) => Sc21348 {
            result: 1,
            drop_list: vec![],
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn island_book_award_grants_reached_points_once() {
        let path = std::env::temp_dir().join(format!("island-book-award-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(
            path.join("island_illustrated_guide.json"),
            r#"{"7":{"type":4,"unlock_id":55,"collect_add":10}}"#,
        )
        .unwrap();
        std::fs::write(
            path.join("island_collection_reward.json"),
            r#"{"1":{"type":4,"need_exp":10,"award_display":[41,100001,10]}}"#,
        )
        .unwrap();
        let config = crate::island::config::IslandConfig::load(&path).unwrap();
        let mut snapshot = crate::island::snapshot::initial(1, None);
        let book = &mut snapshot.island.private_data.as_mut().unwrap().view_book;
        book.book_list.push(7);
        book.book_collects.push(PbBookCollect {
            id: 7,
            base: 10,
            lv_list: vec![],
            star_list: vec![],
        });
        assert_eq!(
            claim_award(&mut snapshot, &config, 1, 42).unwrap().number,
            10
        );
        assert!(claim_award(&mut snapshot, &config, 1, 42).is_none());
        let private = Sc21201::decode(snapshot.encode_to_vec().as_slice())
            .unwrap()
            .island
            .private_data
            .unwrap();
        assert_eq!(private.view_book.book_awards, vec![1]);
        assert_eq!(private.item_list[0].num, 10);
        std::fs::remove_dir_all(path).unwrap();
    }
}
