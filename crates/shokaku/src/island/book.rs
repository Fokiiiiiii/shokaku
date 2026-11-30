use crate::network::router::{Commander, Ctx};
use crate::proto::*;
use prost::Message;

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
packet!(Card, Cs21338, Sc21339, 21338);
packet!(Condition, Cs21340, Sc21341, 21340);
packet!(Unlock, Cs21343, Sc21344, 21343);
packet!(Points, Cs21345, Sc21346, 21345);

pub(crate) fn record_item(
    book: &mut PbViewBook,
    config: &super::config::IslandConfig,
    id: u32,
    num: u32,
) -> Option<PbIslandItem> {
    if num == 0
        || !config
            .book
            .values()
            .any(|entry| entry.r#type == 3 && entry.unlock_id == id)
    {
        return None;
    }
    super::shop_ops::add(&mut book.item_list, id, num)?;
    if let Some(cond) = book.cond_list.iter_mut().find(|cond| cond.r#type == 3) {
        if !cond.unlock_ids.contains(&id) {
            cond.unlock_ids.push(id);
        }
    } else {
        book.cond_list.push(PbBookCond {
            r#type: 3,
            unlock_ids: vec![id],
        });
    }
    Some(PbIslandItem { id, num })
}

fn update<T>(
    ctx: &Ctx<'_>,
    commander: Commander,
    f: impl FnOnce(&mut Sc21201) -> Option<T>,
) -> Option<Result<T, crate::player::store::StoreError<()>>> {
    ctx.player_state?.write(Some(commander.0), |doc| {
        let mut snapshot = match &doc.island {
            Some(saved) => Sc21201::decode(saved.snapshot.as_slice()).map_err(|_| ())?,
            None => crate::island::snapshot::initial(commander.0, ctx.gamedata),
        };
        let result = f(&mut snapshot).ok_or(())?;
        if let Some(data) = ctx.gamedata {
            super::buildings::refresh(&mut snapshot.island.public_data, &data.island);
        }
        let saved = crate::island::snapshot::IslandState {
            snapshot: snapshot.encode_to_vec(),
        };
        if !saved.valid(commander.0) {
            return Err(());
        }
        doc.island = Some(saved);
        Ok(result)
    })
}

pub fn card(ctx: &Ctx<'_>, commander: Commander, req: Cs21338) -> Option<Sc21339> {
    let config = &ctx.gamedata?.island;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let snapshot = doc
            .island
            .as_ref()
            .and_then(|s| Sc21201::decode(s.snapshot.as_slice()).ok())
            .unwrap_or_else(|| crate::island::snapshot::initial(commander.0, ctx.gamedata));
        let finished = &snapshot
            .island
            .private_data
            .as_ref()
            .ok_or(())?
            .achievement_sys
            .finish_list;
        let limit = config.number("island_card_achievement_limit").unwrap_or(4) as usize;
        if req.group_list.len() > limit
            || req.group_list.iter().enumerate().any(|(i, group)| {
                req.group_list[..i].contains(group)
                    || !finished.iter().any(|id| {
                        config
                            .achievements
                            .get(id)
                            .is_some_and(|a| a.group == *group)
                    })
            })
        {
            return Err(());
        }
        doc.island_card_social
            .get_or_insert_with(Default::default)
            .groups = req.group_list;
        Ok(())
    })?;
    Some(Sc21339 {
        result: u32::from(result.is_err()),
    })
}

pub fn condition(ctx: &Ctx<'_>, commander: Commander, req: Cs21340) -> Option<Sc21341> {
    let config = &ctx.gamedata?.island;
    let result = update(ctx, commander, |snapshot| {
        if !config
            .book
            .values()
            .any(|e| e.r#type == req.r#type && e.unlock_id == req.cond_id)
        {
            return None;
        }
        let book = &mut snapshot.island.private_data.as_mut()?.view_book;
        if let Some(cond) = book.cond_list.iter_mut().find(|c| c.r#type == req.r#type) {
            if !cond.unlock_ids.contains(&req.cond_id) {
                cond.unlock_ids.push(req.cond_id);
            }
        } else {
            book.cond_list.push(PbBookCond {
                r#type: req.r#type,
                unlock_ids: vec![req.cond_id],
            });
        }
        Some(())
    })?;
    Some(Sc21341 {
        result: u32::from(result.is_err()),
    })
}

fn unlock_book(
    snapshot: &mut Sc21201,
    config: &crate::island::config::IslandConfig,
    ids: &[u32],
) -> Option<Vec<Dropinfo>> {
    let ships = &snapshot.island.public_data.ship_sys.ship_list;
    let private = snapshot.island.private_data.as_mut()?;
    let book = &mut private.view_book;
    let mut drops = Vec::new();
    for id in ids {
        let entry = config.book.get(id)?;
        let met = book
            .cond_list
            .iter()
            .any(|c| c.r#type == entry.r#type && c.unlock_ids.contains(&entry.unlock_id))
            || (entry.r#type == 1 && ships.iter().any(|s| s.id == entry.unlock_id))
            || (entry.r#type == 4
                && private
                    .fish_sys
                    .fish_weight
                    .iter()
                    .any(|f| f.fish_id == entry.unlock_id));
        if !met || book.book_list.contains(id) {
            return None;
        }
        book.book_list.push(*id);
        book.book_collects.push(PbBookCollect {
            id: *id,
            base: entry.collect_add,
            lv_list: vec![],
            star_list: vec![],
        });
        for [kind, item_id, number] in &entry.award_unlock {
            if *kind == 43 {
                if !snapshot.island.public_data.ability_list.contains(item_id) {
                    snapshot.island.public_data.ability_list.push(*item_id);
                }
                drops.push(Dropinfo {
                    r#type: *kind,
                    id: *item_id,
                    number: *number,
                });
                continue;
            }
            if *kind != 41 {
                return None;
            }
            if let Some(item) = private.item_list.iter_mut().find(|i| i.id == *item_id) {
                item.num += number;
            } else {
                private.item_list.push(PbIslandItem {
                    id: *item_id,
                    num: *number,
                });
            }
            drops.push(Dropinfo {
                r#type: *kind,
                id: *item_id,
                number: *number,
            });
        }
    }
    Some(drops)
}
pub fn unlock(ctx: &Ctx<'_>, commander: Commander, req: Cs21343) -> Option<Sc21344> {
    let config = &ctx.gamedata?.island;
    let result = update(ctx, commander, |s| unlock_book(s, config, &req.book_ids))?;
    Some(match result {
        Ok(drop_list) => Sc21344 {
            result: 0,
            drop_list,
        },
        Err(_) => Sc21344 {
            result: 1,
            drop_list: vec![],
        },
    })
}
fn add_steps(list: &mut Vec<PbLvCollect>, steps: &[[u32; 2]], reached: impl Fn(u32) -> bool) {
    for [lv, value] in steps {
        if reached(*lv) && !list.iter().any(|v| v.lv == *lv) {
            list.push(PbLvCollect {
                lv: *lv,
                value: *value,
            });
        }
    }
}
fn collect_points(
    snapshot: &mut Sc21201,
    config: &crate::island::config::IslandConfig,
    ids: &[u32],
) -> Option<Vec<PbBookCollect>> {
    let ships = &snapshot.island.public_data.ship_sys.ship_list;
    let private = snapshot.island.private_data.as_mut()?;
    let book = &mut private.view_book;
    let mut result = Vec::new();
    for id in ids {
        let entry = config.book.get(id)?;
        if !book.book_list.contains(id) {
            return None;
        }
        if !book.book_collects.iter().any(|c| c.id == *id) {
            book.book_collects.push(PbBookCollect {
                id: *id,
                base: entry.collect_add,
                lv_list: vec![],
                star_list: vec![],
            });
        }
        let collect = book.book_collects.iter_mut().find(|c| c.id == *id)?;
        match entry.r#type {
            1 => {
                if let Some(ship) = ships.iter().find(|s| s.id == entry.unlock_id) {
                    add_steps(&mut collect.lv_list, &entry.collect_upgrade, |v| {
                        v <= ship.lv
                    });
                    add_steps(&mut collect.star_list, &entry.collect_star, |v| {
                        v <= ship.break_lv
                    });
                }
            }
            3 => {
                let count = book
                    .item_list
                    .iter()
                    .find(|i| i.id == entry.unlock_id)
                    .map_or(0, |i| i.num);
                add_steps(&mut collect.star_list, &entry.collect_star, |v| v <= count);
            }
            4 => {
                if let Some(fish) = private
                    .fish_sys
                    .fish_weight
                    .iter()
                    .find(|f| f.fish_id == entry.unlock_id)
                {
                    add_steps(&mut collect.star_list, &entry.collect_star, |v| {
                        fish.gold_state == 3 || fish.gold_state == v
                    });
                }
            }
            _ => (),
        }
        result.push(collect.clone());
    }
    Some(result)
}
pub fn points(ctx: &Ctx<'_>, commander: Commander, req: Cs21345) -> Option<Sc21346> {
    let config = &ctx.gamedata?.island;
    let result = update(ctx, commander, |s| collect_points(s, config, &req.book_ids))?;
    Some(match result {
        Ok(collect_list) => Sc21346 {
            result: 0,
            collect_list,
        },
        Err(_) => Sc21346 {
            result: 1,
            collect_list: vec![],
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn island_book_unlocks_and_collects_points() {
        let path = std::env::temp_dir().join(format!("island-book-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(path.join("island_illustrated_guide.json"), r#"{"7":{"type":4,"unlock_id":55,"collect_add":10,"collect_upgrade":[],"collect_star":[[1,5],[2,7]],"award_unlock":[[43,3201003,1]]}}"#).unwrap();
        let config = crate::island::config::IslandConfig::load(&path).unwrap();
        let mut snapshot = crate::island::snapshot::initial(1, None);
        let private = snapshot.island.private_data.as_mut().unwrap();
        private.view_book.cond_list.push(PbBookCond {
            r#type: 4,
            unlock_ids: vec![55],
        });
        private.fish_sys.fish_weight.push(PbFishWeight {
            fish_id: 55,
            min_weight: 1,
            max_weight: 2,
            gold_state: 3,
        });
        assert_eq!(
            unlock_book(&mut snapshot, &config, &[7]).unwrap()[0].id,
            3201003
        );
        assert!(snapshot.island.public_data.ability_list.contains(&3201003));
        let points = collect_points(&mut snapshot, &config, &[7]).unwrap();
        assert_eq!(points[0].base, 10);
        assert_eq!(points[0].star_list.len(), 2);
        assert_eq!(
            collect_points(&mut snapshot, &config, &[7]).unwrap()[0]
                .star_list
                .len(),
            2
        );
        let decoded = Sc21201::decode(snapshot.encode_to_vec().as_slice()).unwrap();
        assert_eq!(
            decoded.island.private_data.unwrap().view_book.book_list,
            vec![7]
        );
        std::fs::remove_dir_all(path).unwrap();
    }
}
