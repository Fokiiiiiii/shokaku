use crate::proto::{Cs21016, PbGoods, PbShop, Sc21017, Sc21201};
use prost::Message;

pub struct IslandShop;

impl crate::packet::Packet for IslandShop {
    const REQUEST: u16 = 21016;
    const RESPONSE: u16 = 21017;
    type Request = Cs21016;
    type Response = Sc21017;
}

pub(crate) fn anchor(region: &str) -> u32 {
    match region {
        "EN" => 1_606_114_800,
        "CN" | "TW" => 1_606_060_800,
        _ => 1_606_057_200,
    }
}

pub(crate) fn get_shop(
    config: &crate::island::config::IslandConfig,
    snapshot: &mut Sc21201,
    shop_id: u32,
    now: u32,
    anchor: u32,
) -> Option<PbShop> {
    let shop = config.shops.get(&shop_id)?;
    if shop.shop_type == 2 {
        return snapshot
            .island
            .private_data
            .as_ref()?
            .shop_list
            .iter()
            .find(|item| item.id == shop_id && now < item.exist_time)
            .cloned();
    }
    if shop.shop_type != 1 {
        return None;
    }
    let normal = config.normal_shops.get(&shop_id)?;
    let (_, end) = normal.exist_time.window(now, anchor)?;
    if !normal
        .unlock
        .iter()
        .all(|id| snapshot.island.public_data.ability_list.contains(id))
    {
        return None;
    }
    let private = snapshot.island.private_data.as_mut()?;
    let previous = private
        .shop_list
        .iter()
        .find(|item| item.id == shop_id)
        .cloned();
    let mut result = previous.unwrap_or(PbShop {
        id: shop_id,
        exist_time: end,
        refresh_time: 0,
        goods_list: Vec::new(),
        refresh_count: 0,
    });
    result.exist_time = end;
    if normal.refresh_time > 0 {
        if result.refresh_time != 0 && now >= result.refresh_time {
            result.goods_list.clear();
            result.refresh_count = 0;
        }
        if result.refresh_time == 0 || now >= result.refresh_time {
            result.refresh_time =
                crate::island::config::next_boundary(now, anchor, normal.refresh_time);
        }
    } else {
        result.refresh_time = 0;
    }
    result
        .goods_list
        .retain(|item| shop.goods_id.contains(&item.id) && config.goods.contains_key(&item.id));
    for id in &shop.goods_id {
        if config.goods.contains_key(id) && !result.goods_list.iter().any(|item| item.id == *id) {
            result.goods_list.push(PbGoods { id: *id, num: 0 });
        }
    }
    private.shop_list.retain(|item| item.id != shop_id);
    private.shop_list.push(result.clone());
    Some(result)
}

pub fn route(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: Cs21016,
) -> Option<Sc21017> {
    let failure = || Sc21017 {
        result: 1,
        shop_info: None,
    };
    let Some(config) = ctx.gamedata.map(|data| &data.island) else {
        return Some(failure());
    };
    let Some(state) = ctx.player_state else {
        return Some(failure());
    };
    let now = ctx.clock.unix_seconds();
    let result = state.write(Some(commander.0), |doc| {
        let mut snapshot = match &doc.island {
            Some(saved) => Sc21201::decode(saved.snapshot.as_slice()).map_err(|_| ())?,
            None => crate::island::snapshot::initial(commander.0, ctx.gamedata),
        };
        let season = config
            .season()
            .filter(|(_, season)| season.shop_id.contains(&request.shop_id))
            .map(|(id, _)| id);
        if let Some(season_id) = season {
            let old_season = doc
                .island_shop_seasons
                .get(&request.shop_id)
                .copied()
                .or_else(|| {
                    snapshot
                        .island
                        .private_data
                        .as_ref()
                        .map(|private| private.season.id)
                        .filter(|id| *id != 0)
                });
            if old_season.is_some_and(|old| old != season_id)
                && let Some(private) = snapshot.island.private_data.as_mut()
            {
                private.shop_list.retain(|shop| shop.id != request.shop_id);
            }
            if doc.island_shop_seasons.len() >= 1024
                && !doc.island_shop_seasons.contains_key(&request.shop_id)
            {
                return Err(());
            }
            doc.island_shop_seasons.insert(request.shop_id, season_id);
        }
        let shop = get_shop(
            config,
            &mut snapshot,
            request.shop_id,
            now,
            anchor(&doc.region),
        )
        .ok_or(())?;
        let saved = crate::island::snapshot::IslandState {
            snapshot: snapshot.encode_to_vec(),
        };
        if !saved.valid(commander.0) {
            return Err(());
        }
        doc.island = Some(saved);
        Ok(shop)
    })?;
    Some(match result {
        Ok(shop_info) => Sc21017 {
            result: 0,
            shop_info: Some(shop_info),
        },
        Err(_) => Sc21017 {
            result: 1,
            shop_info: None,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uninitialized_shops_are_rejected() {
        let clock = crate::network::router::FixedClock(0);
        let ctx = crate::network::router::Ctx {
            player_state: None,
            grant: None,
            snapshot: None,
            gamedata: None,
            clock: &clock,
        };
        for shop_id in [0, 1, u32::MAX] {
            let response = route(
                &ctx,
                crate::network::router::Commander(1),
                Cs21016 { shop_id },
            )
            .unwrap();
            assert_ne!(response.result, 0);
            assert!(response.shop_info.is_none());
        }
    }

    #[test]
    fn configured_shop_preserves_counts_and_refreshes_at_boundary() {
        let path = std::env::temp_dir().join(format!("shokaku-island-shop-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        for (name, data) in [
            (
                "island_shop_template.json",
                r#"{"10":{"shop_type":1,"goods_id":[101,102]}}"#,
            ),
            (
                "island_shop_normal_template.json",
                r#"{"10":{"exist_time":"always","unlock":[],"refresh_time":60}}"#,
            ),
            (
                "island_shop_goods.json",
                r#"{"101":{"unlock":[],"time":"always","limited_num":3},"102":{"unlock":[],"time":"always","limited_num":0}}"#,
            ),
        ] {
            std::fs::write(path.join(name), data).unwrap();
        }
        let config = crate::island::config::IslandConfig::load(&path).unwrap();
        let mut snapshot = crate::island::snapshot::initial(1, None);
        let first = get_shop(&config, &mut snapshot, 10, 100, 0).unwrap();
        assert_eq!(first.refresh_time, 120);
        assert_eq!(first.goods_list.len(), 2);
        snapshot.island.private_data.as_mut().unwrap().shop_list[0].goods_list[0].num = 2;
        assert_eq!(
            get_shop(&config, &mut snapshot, 10, 119, 0)
                .unwrap()
                .goods_list[0]
                .num,
            2
        );
        let refreshed = get_shop(&config, &mut snapshot, 10, 120, 0).unwrap();
        assert_eq!(refreshed.goods_list[0].num, 0);
        assert_eq!(refreshed.refresh_time, 180);
        assert!(get_shop(&config, &mut snapshot, 11, 120, 0).is_none());
        std::fs::remove_dir_all(path).unwrap();
    }
}
