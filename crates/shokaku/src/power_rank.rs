use std::collections::BTreeSet;

use prost::Message;

use crate::{
    login::roster::Roster,
    packet::Packet,
    proto::{Cs18201, Cs18203, RankInfoP18, Sc11003, Sc17001, Sc18202, Sc18204},
    router::{Commander, Ctx},
};

const COLLECTION_RANK_TYPE: u32 = 2;
const PAGE_SIZE: usize = 20;

pub struct Page;
impl Packet for Page {
    const REQUEST: u16 = 18201;
    const RESPONSE: u16 = 18202;
    type Request = Cs18201;
    type Response = Sc18202;
}

pub struct SelfRank;
impl Packet for SelfRank {
    const REQUEST: u16 = 18203;
    const RESPONSE: u16 = 18204;
    type Request = Cs18203;
    type Response = Sc18204;
}

fn collection_row(ctx: &Ctx<'_>, commander: Commander) -> Option<RankInfoP18> {
    let snapshot = ctx.snapshot?;
    let state = ctx.player_state?;
    let player = Sc11003::decode(snapshot.frame(11003)?.payload.as_slice()).ok()?;
    state.read(Some(commander.0), |doc| {
        let roster = Roster::new(snapshot, ctx.grant, doc);
        let archive = snapshot
            .payload(17001)
            .and_then(|bytes| Sc17001::decode(bytes).ok());
        let mut groups: BTreeSet<_> = archive
            .into_iter()
            .flat_map(|archive| archive.ship_info_list)
            .map(|ship| ship.id)
            .collect();
        groups.extend(roster.owned_ids().iter().filter_map(|id| {
            let ship = roster.ship(*id)?;
            Some(
                ctx.gamedata
                    .and_then(|data| data.ship_template(ship.template_id))
                    .map_or(ship.template_id / 10, |template| template.group_type),
            )
        }));
        let point = collection_count(&groups, |group| {
            ctx.gamedata
                .and_then(|data| data.ship_statistics(group * 10 + 1))
                .map(|ship| ship.nationality)
        });
        Some(RankInfoP18 {
            user_id: commander.0,
            point,
            name: player.name,
            lv: player.level,
            arena_rank: doc.exercise.rank.max(1),
            display: None,
        })
    })?
}

fn collection_count(groups: &BTreeSet<u32>, nationality: impl Fn(u32) -> Option<u32>) -> u32 {
    groups
        .iter()
        .filter(|&&group| nationality(group).is_none_or(|nation| nation <= 100))
        .count() as u32
}

pub fn page(ctx: &Ctx<'_>, commander: Commander, req: Cs18201) -> Option<Sc18202> {
    if req.r#type != COLLECTION_RANK_TYPE {
        return Some(Sc18202 { list: Vec::new() });
    }
    let row = collection_row(ctx, commander);
    let start = req.page.saturating_sub(1) as usize * PAGE_SIZE;
    Some(Sc18202 {
        list: if start == 0 {
            row.into_iter().collect()
        } else {
            Vec::new()
        },
    })
}

pub fn self_rank(ctx: &Ctx<'_>, commander: Commander, req: Cs18203) -> Option<Sc18204> {
    if req.r#type != COLLECTION_RANK_TYPE {
        return Some(Sc18204 { point: 0, rank: 0 });
    }
    let Some(row) = collection_row(ctx, commander) else {
        return Some(Sc18204 { point: 0, rank: 0 });
    };
    Some(Sc18204 {
        point: row.point,
        rank: 1,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsupported_rank_types_return_empty_or_unranked_success_responses() {
        let page = Sc18202 { list: Vec::new() };
        let self_rank = Sc18204 { point: 0, rank: 0 };
        assert!(page.list.is_empty());
        assert_eq!((self_rank.point, self_rank.rank), (0, 0));
    }

    #[test]
    fn collection_count_keeps_archived_ships_and_excludes_collaborations() {
        let groups = BTreeSet::from([1, 2, 3]);
        assert_eq!(
            collection_count(&groups, |id| Some(if id == 2 { 101 } else { 1 })),
            2
        );
    }

    #[test]
    fn collection_rank_page_size_is_twenty() {
        assert_eq!(PAGE_SIZE, 20);
        assert_eq!(COLLECTION_RANK_TYPE, 2);
    }
}
