use crate::proto::{Cs21006, PbIslandItem, Sc21007, Sc21201};
use prost::Message;

pub struct IslandOverflow;

impl crate::packet::Packet for IslandOverflow {
    const REQUEST: u16 = 21006;
    const RESPONSE: u16 = 21007;
    type Request = Cs21006;
    type Response = Sc21007;
}

fn transfer(
    snapshot: &mut Sc21201,
    config: &crate::island::config::IslandConfig,
) -> Option<Vec<PbIslandItem>> {
    let public = &snapshot.island.public_data;
    let mut capacity = config.storage.get(&public.storage_level)?.capacity;
    for id in &public.ability_list {
        let ability = config.abilities.get(id)?;
        if ability.r#type == 6 {
            capacity = capacity.checked_add(ability.effect)?;
        }
    }
    let private = snapshot.island.private_data.as_mut()?;
    let mut items = private.item_list.clone();
    let mut overflow = private.item_list_cache.clone();
    let mut used = 0u32;
    for item in &items {
        let definition = config.items.get(&item.id)?;
        if definition.r#type == 1 && item.num > 0 {
            used = used.checked_add(if definition.group_max == 0 {
                1
            } else {
                item.num.div_ceil(definition.group_max)
            })?;
        }
    }
    overflow.sort_by_key(|item| {
        (
            std::cmp::Reverse(config.items.get(&item.id).map_or(0, |d| d.rarity)),
            item.id,
        )
    });
    let mut moved = Vec::new();
    for item in &mut overflow {
        let definition = config.items.get(&item.id)?;
        let existing = items.iter().position(|entry| entry.id == item.id);
        let old = existing.map_or(0, |index| items[index].num);
        let count = if definition.r#type != 1 {
            item.num
        } else if definition.group_max == 0 {
            if old > 0 || used < capacity {
                item.num
            } else {
                0
            }
        } else {
            let old_slots = old.div_ceil(definition.group_max);
            let max = (u64::from(old_slots) + u64::from(capacity.saturating_sub(used)))
                * u64::from(definition.group_max);
            item.num
                .min(u32::try_from(max.saturating_sub(u64::from(old))).unwrap_or(u32::MAX))
        };
        if count == 0 {
            continue;
        }
        let new = old.checked_add(count)?;
        if definition.r#type == 1 {
            let slots = |n: u32| {
                if n == 0 {
                    0
                } else if definition.group_max == 0 {
                    1
                } else {
                    n.div_ceil(definition.group_max)
                }
            };
            used = used.checked_add(slots(new) - slots(old))?;
        }
        if let Some(index) = existing {
            items[index].num = new;
        } else {
            items.push(PbIslandItem {
                id: item.id,
                num: new,
            });
        }
        item.num -= count;
        moved.push(PbIslandItem {
            id: item.id,
            num: count,
        });
    }
    overflow.retain(|item| item.num > 0);
    private.item_list = items;
    private.item_list_cache = overflow;
    Some(moved)
}

pub fn route(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: Cs21006,
) -> Option<Sc21007> {
    let failure = || Sc21007 {
        result: 1,
        item_list: Vec::new(),
    };
    if request.r#type != 0 {
        return Some(failure());
    }
    let Some(config) = ctx.gamedata.map(|data| &data.island) else {
        return Some(failure());
    };
    let state = ctx.player_state?;
    let result = state.write(Some(commander.0), |doc| {
        let mut snapshot = match &doc.island {
            Some(saved) => Sc21201::decode(saved.snapshot.as_slice()).map_err(|_| ())?,
            None => crate::island::snapshot::initial(commander.0, ctx.gamedata),
        };
        let item_list = transfer(&mut snapshot, config).ok_or(())?;
        let saved = crate::island::snapshot::IslandState {
            snapshot: snapshot.encode_to_vec(),
        };
        if !saved.valid(commander.0) {
            return Err(());
        }
        doc.island = Some(saved);
        Ok(item_list)
    })?;
    Some(match result {
        Ok(item_list) => Sc21007 {
            result: 0,
            item_list,
        },
        Err(_) => failure(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn island_overflow_respects_capacity_priority_and_repeat() {
        let path = std::env::temp_dir().join(format!("island-overflow-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(
            path.join("island_storage_level.json"),
            r#"{"1":{"capacity":1}}"#,
        )
        .unwrap();
        std::fs::write(path.join("island_item_data_template.json"), r#"{"1":{"type":1,"group_max":3,"rarity":1},"2":{"type":1,"group_max":0,"rarity":2},"3":{"type":2,"group_max":0,"rarity":1}}"#).unwrap();
        let config = crate::island::config::IslandConfig::load(&path).unwrap();
        let mut snapshot = crate::island::snapshot::initial(1, None);
        snapshot
            .island
            .private_data
            .as_mut()
            .unwrap()
            .item_list_cache = vec![
            PbIslandItem { id: 1, num: 5 },
            PbIslandItem { id: 2, num: 2 },
            PbIslandItem { id: 3, num: 1 },
        ];
        let moved = transfer(&mut snapshot, &config).unwrap();
        assert_eq!(
            moved,
            vec![
                PbIslandItem { id: 2, num: 2 },
                PbIslandItem { id: 3, num: 1 }
            ]
        );
        assert!(transfer(&mut snapshot, &config).unwrap().is_empty());
        snapshot
            .island
            .private_data
            .as_mut()
            .unwrap()
            .item_list
            .retain(|item| item.id != 2);
        assert_eq!(
            transfer(&mut snapshot, &config).unwrap(),
            vec![PbIslandItem { id: 1, num: 3 }]
        );
        assert_eq!(
            snapshot.island.private_data.unwrap().item_list_cache,
            vec![PbIslandItem { id: 1, num: 2 }]
        );
        std::fs::remove_dir_all(path).unwrap();
    }
}
