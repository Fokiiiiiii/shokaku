use super::config::IslandConfig;
use crate::network::router::{Commander, Ctx};
use crate::proto::*;
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub struct ShopRefresh;
impl crate::packet::Packet for ShopRefresh {
    const REQUEST: u16 = 21020;
    const RESPONSE: u16 = 21021;
    type Request = Cs21020;
    type Response = Sc21021;
}

pub struct SeasonOrOrderSync;
impl crate::packet::Packet for SeasonOrOrderSync {
    const REQUEST: u16 = 21024;
    const RESPONSE: u16 = 21025;
    type Request = Cs21024;
    type Response = Sc21025;
}

pub struct UseItem;
impl crate::packet::Packet for UseItem {
    const REQUEST: u16 = 21026;
    const RESPONSE: u16 = 21027;
    type Request = Cs21026;
    type Response = Sc21027;
}

pub struct RefreshTasks;
impl crate::packet::Packet for RefreshTasks {
    const REQUEST: u16 = 21030;
    const RESPONSE: u16 = 21031;
    type Request = Cs21030;
    type Response = Sc21031;
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskRefreshState {
    pub daily: u32,
    pub weekly: u32,
}

fn transact<T>(
    ctx: &Ctx<'_>,
    commander: Commander,
    f: impl FnOnce(
        &mut Sc21201,
        &crate::island::config::IslandConfig,
        u32,
        &str,
        &mut crate::player::document::PlayerDocument,
    ) -> Option<T>,
) -> Option<Result<T, crate::player::store::StoreError<()>>> {
    let config = &ctx.gamedata?.island;
    ctx.player_state?.write(Some(commander.0), |doc| {
        let mut snapshot = match &doc.island {
            Some(saved) => Sc21201::decode(saved.snapshot.as_slice()).map_err(|_| ())?,
            None => crate::island::snapshot::initial(commander.0, ctx.gamedata),
        };
        let region = doc.region.clone();
        let value = f(
            &mut snapshot,
            config,
            ctx.clock.unix_seconds(),
            &region,
            doc,
        )
        .ok_or(())?;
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

pub fn shop_refresh(ctx: &Ctx<'_>, commander: Commander, request: Cs21020) -> Option<Sc21021> {
    let result = transact(ctx, commander, |snapshot, config, now, region, _| {
        let normal = config.normal_shops.get(&request.shop_id)?;
        if normal.refresh_set == 0 || normal.refresh_free > 1 {
            return None;
        }
        let existing = snapshot
            .island
            .private_data
            .as_ref()?
            .shop_list
            .iter()
            .find(|shop| shop.id == request.shop_id)?
            .clone();
        if existing.exist_time <= now || existing.refresh_count >= normal.refresh_set {
            return None;
        }
        let mut cost = None;
        if !(normal.refresh_free == 1 && existing.refresh_count == 0) {
            let values = normal.refresh_player.as_array()?;
            if values.len() >= 3 {
                let kind = values[0].as_u64()? as u32;
                let id = values[1].as_u64()? as u32;
                let amount = values[2].as_u64()? as u32;
                if amount > 0 {
                    if kind != 41 {
                        return None;
                    }
                    cost = Some((id, amount));
                }
            }
        }
        if let Some((id, amount)) = cost {
            let item = snapshot
                .island
                .private_data
                .as_mut()?
                .item_list
                .iter_mut()
                .find(|item| item.id == id)?;
            item.num = item.num.checked_sub(amount)?;
            snapshot
                .island
                .private_data
                .as_mut()?
                .item_list
                .retain(|item| item.num > 0);
        }
        let private = snapshot.island.private_data.as_mut()?;
        let shop = private
            .shop_list
            .iter_mut()
            .find(|shop| shop.id == request.shop_id)?;
        shop.refresh_count = shop.refresh_count.checked_add(1)?;
        shop.goods_list.clear();
        let info = crate::island::shop::get_shop(
            config,
            snapshot,
            request.shop_id,
            now,
            crate::island::shop::anchor(region),
        )?;
        Some(info)
    })?;
    Some(match result {
        Ok(shop_info) => Sc21021 {
            result: 0,
            shop_info: Some(shop_info),
        },
        Err(_) => Sc21021 {
            result: 1,
            shop_info: None,
        },
    })
}

pub fn season_or_order_sync(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: Cs21024,
) -> Option<Sc21025> {
    let result = transact(ctx, commander, |snapshot, config, now, region, doc| {
        if request.r#type == 0 {
            let private = snapshot.island.private_data.as_mut()?;
            let current = config.number("season_now").unwrap_or(private.season.id);
            let ended = config
                .seasons
                .get(&private.season.id)
                .and_then(|season| {
                    season
                        .time
                        .end_timestamp(crate::island::shop::anchor(region))
                })
                .is_some_and(|end| now >= end);
            if private.season.id >= current || !ended {
                return None;
            }
            let review = reset_season(private, config, current);
            return Some((Some(review), None));
        }
        super::order_submit::refresh_period(snapshot, doc, now);
        super::order_submit::refresh(snapshot, config, now);
        super::order_ops::refresh_firm(snapshot, config, now, region);
        Some((
            None,
            Some(snapshot.island.private_data.as_ref()?.order_system.clone()),
        ))
    })?;
    Some(match result {
        Ok((season_review, order_sys)) => Sc21025 {
            result: 0,
            drop_list: Vec::new(),
            season_review,
            order_sys,
        },
        Err(_) => Sc21025 {
            result: 1,
            drop_list: Vec::new(),
            season_review: None,
            order_sys: None,
        },
    })
}

fn reset_season(
    private: &mut PbIslandPrivate,
    config: &IslandConfig,
    current: u32,
) -> PbIslandSeasonReview {
    private.item_list.retain(|item| {
        config
            .items
            .get(&item.id)
            .is_none_or(|row| row.convert != 1)
    });
    private.item_list_cache.clear();
    let mut review = PbIslandSeasonReview {
        id: private.season.id,
        count_list: private.season.count_list.clone(),
    };
    review
        .count_list
        .retain(|row| row.key != SEASON_REVIEW_POINTS);
    review.count_list.push(Kvdata {
        key: SEASON_REVIEW_POINTS,
        value: private.season.pt,
    });
    private.season_review_list.push(review.clone());
    private.season = PbIslandSeason {
        id: current,
        ..Default::default()
    };
    review
}

pub(crate) const SEASON_REVIEW_POINTS: u32 = 4;

pub fn use_item(_ctx: &Ctx<'_>, _commander: Commander, _request: Cs21026) -> Option<Sc21027> {
    Some(Sc21027 {
        result: 1,
        drop_list: Vec::new(),
        ship_list: Vec::new(),
    })
}

fn seeded_order(mut ids: Vec<u32>, count: usize, seed: u32) -> Vec<u32> {
    let mut state = seed.max(1);
    for i in (1..ids.len()).rev() {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        ids.swap(i, state as usize % (i + 1));
    }
    ids.truncate(count);
    ids
}

fn week_start(now: u32, offset: u32) -> u32 {
    let adjusted = now.saturating_sub(offset);
    adjusted.saturating_sub((adjusted / 86_400 + 3) % 7 * 86_400)
}

pub fn refresh_tasks(ctx: &Ctx<'_>, commander: Commander, _: Cs21030) -> Option<Sc21031> {
    let result = transact(ctx, commander, |snapshot, config, now, region, doc| {
        let day_end = crate::island::trade::day_end(now, region);
        let day_start = day_end.saturating_sub(86_400);
        let offset = crate::island::shop::anchor(region);
        let week = week_start(now, offset);
        let refresh = doc
            .island_task_refresh
            .get_or_insert_with(TaskRefreshState::default);
        let daily_due = refresh.daily != day_start;
        let weekly_due = refresh.weekly != week;
        let pool_for = |kind: u32| {
            let mut pool = config
                .tasks
                .iter()
                .filter_map(|(&id, task)| {
                    (task.r#type == kind
                        && crate::island::tasks::unlocked(snapshot, task, now, region))
                    .then_some(id)
                })
                .collect::<Vec<_>>();
            pool.sort_unstable();
            pool
        };
        let daily_pool = daily_due.then(|| pool_for(3));
        let weekly_pool = weekly_due.then(|| pool_for(4));
        let mut removed = Vec::new();
        let mut removed_finish = Vec::new();
        let info = &mut snapshot.island.public_data.task_info;
        let mut refresh_kind = |kind: u32, count: usize, until: u32, pool: Vec<u32>| {
            let mut old_ids = BTreeSet::new();
            for task in &info.task_list {
                if config
                    .tasks
                    .get(&task.id)
                    .is_some_and(|entry| entry.r#type == kind)
                {
                    old_ids.insert(task.id);
                }
            }
            info.task_list.retain(|task| !old_ids.contains(&task.id));
            removed.extend(old_ids);
            let mut finished = BTreeSet::new();
            for id in &info.task_id_list_finish {
                if config
                    .tasks
                    .get(id)
                    .is_some_and(|entry| entry.r#type == kind)
                {
                    finished.insert(*id);
                }
            }
            info.task_id_list_finish.retain(|id| !finished.contains(id));
            removed_finish.extend(finished);
            info.task_list_random.retain(|offer| {
                config
                    .tasks
                    .get(&offer.task_id)
                    .is_none_or(|entry| entry.r#type != kind)
            });
            let offers = seeded_order(pool, count, now ^ commander.0 ^ kind);
            info.task_list_random
                .extend(offers.into_iter().map(|task_id| PbTaskRandom {
                    task_id,
                    timestamp: until,
                }));
        };
        if daily_due {
            let count = config.number("island_daily_task_num").unwrap_or(3) as usize;
            refresh_kind(3, count, day_end, daily_pool.unwrap_or_default());
            refresh.daily = day_start;
        }
        if weekly_due {
            let count = config
                .setting_value("task_weekly")
                .and_then(serde_json::Value::as_array)
                .map_or(0, Vec::len);
            refresh_kind(
                4,
                count,
                week.saturating_add(7 * 86_400),
                weekly_pool.unwrap_or_default(),
            );
            info.week_daily_task_num = 0;
            refresh.weekly = week;
        }
        let offers = info.task_list_random.clone();
        Some(Sc21031 {
            remove_task_list: removed,
            remove_task_finish: removed_finish,
            task_list: Vec::new(),
            task_list_random: offers,
        })
    })?;
    Some(result.unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn season_reset_preserves_only_nonconvertible_warehouse_items_and_archives_points() {
        let path =
            std::env::temp_dir().join(format!("shokaku-season-reset-{}", std::process::id()));
        std::fs::create_dir(&path).unwrap();
        std::fs::write(
            path.join("island_item_data_template.json"),
            r#"{"9":{"type":1,"group_max":0,"rarity":1,"convert":1}}"#,
        )
        .unwrap();
        let config = IslandConfig::load(&path).unwrap();
        let mut snapshot = super::super::snapshot::initial(3, None);
        let private = snapshot.island.private_data.as_mut().unwrap();
        private.season.id = 4;
        private.season.pt = 240;
        private.item_list = vec![
            PbIslandItem { id: 9, num: 2 },
            PbIslandItem { id: 1, num: 7 },
        ];
        private.item_list_cache = vec![
            PbIslandItem { id: 1, num: 1 },
            PbIslandItem { id: 9, num: 3 },
        ];
        let review = reset_season(private, &config, 5);
        assert_eq!(
            review.count_list,
            vec![Kvdata {
                key: SEASON_REVIEW_POINTS,
                value: 240
            }]
        );
        let saved = Sc21201::decode(snapshot.encode_to_vec().as_slice())
            .unwrap()
            .island
            .private_data
            .unwrap();
        assert_eq!(saved.item_list, vec![PbIslandItem { id: 1, num: 7 }]);
        assert!(saved.item_list_cache.is_empty());
        assert_eq!((saved.season.id, saved.season.pt), (5, 0));
        assert_eq!(saved.season_review_list, vec![review]);
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn offer_selection_is_reproducible_and_limited() {
        let ids = vec![1, 2, 3, 4, 5];
        let a = seeded_order(ids.clone(), 3, 1234);
        assert_eq!(a, seeded_order(ids, 3, 1234));
        assert_eq!(a.len(), 3);
    }

    #[test]
    fn weekly_period_starts_on_monday() {
        let monday = 1_793_001_600;
        assert_eq!(week_start(monday, 0), monday);
        assert_eq!(week_start(monday + 3 * 86_400, 0), monday);
    }
}
