use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::*,
};
use prost::Message;

pub struct ResetSeason;
impl Packet for ResetSeason {
    const REQUEST: u16 = 21024;
    const RESPONSE: u16 = 21025;
    type Request = Cs21024;
    type Response = Sc21025;
}

pub struct UseItem;
impl Packet for UseItem {
    const REQUEST: u16 = 21026;
    const RESPONSE: u16 = 21027;
    type Request = Cs21026;
    type Response = Sc21027;
}

pub fn reset_season(ctx: &Ctx<'_>, commander: Commander, request: Cs21024) -> Option<Sc21025> {
    let island_config = &ctx.gamedata?.island;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        if request.r#type != 0 {
            return Err(());
        }
        let current = island_config.number("season_now").ok_or(())?;
        let mut snapshot = match &doc.island {
            Some(saved) => Sc21201::decode(saved.snapshot.as_slice()).map_err(|_| ())?,
            None => crate::island::snapshot::initial(commander.0, ctx.gamedata),
        };
        let private = snapshot.island.private_data.as_mut().ok_or(())?;
        if current <= private.season.id || !island_config.seasons.contains_key(&current) {
            return Err(());
        }
        let old = private.season.clone();
        let review = PbIslandSeasonReview {
            id: old.id,
            count_list: old.count_list,
        };
        private.season_review_list.push(review.clone());
        private.season = PbIslandSeason {
            id: current,
            pt: 0,
            fetch_list: vec![],
            count_list: vec![],
        };
        let saved = crate::island::snapshot::IslandState {
            snapshot: snapshot.encode_to_vec(),
        };
        if !saved.valid(commander.0) {
            return Err(());
        }
        doc.island = Some(saved);
        Ok(review)
    })?;
    Some(match result {
        Ok(season_review) => Sc21025 {
            result: 0,
            drop_list: vec![],
            season_review: Some(season_review),
            order_sys: None,
        },
        Err(_) => Sc21025 {
            result: 1,
            drop_list: vec![],
            season_review: None,
            order_sys: None,
        },
    })
}

pub fn use_item(ctx: &Ctx<'_>, commander: Commander, request: Cs21026) -> Option<Sc21027> {
    let config = &ctx.gamedata?.island;
    let item = config.items.get(&request.id)?;
    if request.count == 0 || item.usage != "usage_island_gift" {
        return Some(Sc21027 {
            result: 1,
            drop_list: vec![],
            ship_list: vec![],
        });
    }
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut snapshot = match &doc.island {
            Some(saved) => Sc21201::decode(saved.snapshot.as_slice()).map_err(|_| ())?,
            None => crate::island::snapshot::initial(commander.0, ctx.gamedata),
        };
        let items = &mut snapshot.island.private_data.as_mut().ok_or(())?.item_list;
        let owned = items
            .iter()
            .find(|entry| entry.id == request.id)
            .ok_or(())?;
        let remaining = owned.num.checked_sub(request.count).ok_or(())?;
        if remaining == 0 {
            items.retain(|entry| entry.id != request.id);
        } else if let Some(entry) = items.iter_mut().find(|entry| entry.id == request.id) {
            entry.num = remaining;
        }
        let saved = crate::island::snapshot::IslandState {
            snapshot: snapshot.encode_to_vec(),
        };
        if !saved.valid(commander.0) {
            return Err(());
        }
        doc.island = Some(saved);
        Ok::<_, ()>(())
    })?;
    Some(Sc21027 {
        result: u32::from(result.is_err()),
        drop_list: vec![],
        ship_list: vec![],
    })
}
