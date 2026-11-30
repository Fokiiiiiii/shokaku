use super::snapshot_transaction::transact;

use super::config::IslandConfig;
use crate::network::router::{Commander, Ctx};
use crate::proto::*;
#[cfg(test)]
use prost::Message;
pub struct SeasonOrOrderSync;
impl crate::packet::Packet for SeasonOrOrderSync {
    const REQUEST: u16 = 21024;
    const RESPONSE: u16 = 21025;
    type Request = Cs21024;
    type Response = Sc21025;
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
}
