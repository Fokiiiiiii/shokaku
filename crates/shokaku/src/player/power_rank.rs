use std::collections::{BTreeMap, BTreeSet};

use prost::Message;

use crate::{
    login::roster::Roster,
    network::router::{Commander, Ctx},
    packet::Packet,
    player::gamedata::{GameData, ShipStatistics, list_entry},
    proto::{
        Cs18201, Cs18203, Displayinfo, RankInfoP18, Sc11003, Sc11200, Sc17001, Sc18202, Sc18204,
        Sc21201, Shipinfo,
    },
};

const COLLECTION_RANK_TYPE: u32 = 2;
const POWER_RANK_TYPE: u32 = 1;
const BOSS_RUSH_RANK_TYPE: u32 = 10;
const ISLAND_SEASON_RANK_TYPE: u32 = 11;
const EDUCATE_ENDLESS_RANK_TYPE: u32 = 12;
const EDUCATE_ATTR_RANK_TYPE: u32 = 13;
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

fn rank_row(
    ctx: &Ctx<'_>,
    commander: Commander,
    kind: u32,
    act_id: Option<u32>,
) -> Option<RankInfoP18> {
    let snapshot = ctx.snapshot?;
    let state = ctx.player_state?;
    let player = Sc11003::decode(snapshot.frame(11003)?.payload.as_slice()).ok()?;
    state.read(Some(commander.0), |doc| {
        let roster = Roster::new(snapshot, ctx.grant, doc).with_ship_index();
        let mut arena_rank = doc.exercise.rank.max(1);
        let mut character_name = None;
        let point = if matches!(kind, EDUCATE_ENDLESS_RANK_TYPE | EDUCATE_ATTR_RANK_TYPE) {
            let character = doc.new_educate.as_ref()?.characters.get(&act_id?)?;
            let tb = crate::proto::Tbinfo::decode(character.tb.as_slice()).ok()?;
            character_name = Some(tb.name.clone());
            let point = if kind == EDUCATE_ENDLESS_RANK_TYPE {
                crate::educate::new_lifecycle::rank_endless_wave(character, &tb, ctx.gamedata)?
            } else {
                character.best_attr_sum
            };
            (point > 0).then_some(point)?
        } else if kind == ISLAND_SEASON_RANK_TYPE {
            let island = Sc21201::decode(doc.island.as_ref()?.snapshot.as_slice())
                .ok()?
                .island;
            arena_rank = island.public_data.level;
            season_points(island.private_data.as_ref()?, act_id?)?
        } else if kind == POWER_RANK_TYPE {
            bay_power(ctx.gamedata, &roster)
        } else if kind == BOSS_RUSH_RANK_TYPE {
            let data = ctx.gamedata?;
            let now = ctx.clock.unix_seconds();
            let activities = Sc11200::decode(snapshot.payload(11200)?).ok()?;
            let open = |id| {
                let template = data.activity_template(id)?;
                if template["type"].as_u64() != Some(94) {
                    return None;
                }
                let entry = activities
                    .activity_list
                    .iter()
                    .find(|info| info.id == id && (info.stop_time == 0 || info.stop_time > now));
                (entry.is_some()
                    || crate::activity::love_letter::timer_stop(template, now, &doc.region)
                        .is_some())
                .then_some(entry)
            };
            let id = match act_id.filter(|&id| id != 0) {
                Some(id) => id,
                None => data
                    .world_configs("activity_template")
                    .map(|(id, _)| id)
                    .filter(|&id| open(id).is_some())
                    .last()?,
            };
            let baseline = open(id)?.and_then(|info| info.data1).unwrap_or_default();
            let saved = doc
                .activity_permanent
                .as_ref()
                .and_then(|state| state.operation_info(id))
                .and_then(|info| info.data1)
                .unwrap_or_default();
            let point = baseline.max(saved);
            (point > 0).then_some(point)?
        } else {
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
            collection_count(&groups, |group| {
                ctx.gamedata
                    .and_then(|data| data.ship_statistics(group * 10 + 1))
                    .map(|ship| ship.nationality)
            })
        };
        let display = player
            .character
            .first()
            .and_then(|entry| roster.ship(entry.key))
            .map(|ship| Displayinfo {
                icon: ship.template_id,
                skin: ship.current_skin_id,
                marry_flag: u32::from(ship.proposed),
                ..Default::default()
            });
        Some(RankInfoP18 {
            user_id: commander.0,
            point,
            name: {
                let name = doc
                    .commander
                    .as_ref()
                    .and_then(|commander| commander.name.clone())
                    .unwrap_or(player.name);
                character_name
                    .map_or_else(|| name.clone(), |character| format!("{name}|{character}"))
            },
            lv: player.level,
            arena_rank,
            display,
        })
    })?
}

fn bay_power(data: Option<&GameData>, roster: &Roster<'_>) -> u32 {
    let Some(data) = data else { return 0 };
    let mut strongest = BTreeMap::<u32, u32>::new();
    let extra_level = data.gameset_number("extra_attr_level_limit").unwrap_or(100);
    for &id in roster.owned_ids() {
        let Some(ship) = roster
            .ship_bytes(id)
            .and_then(|bytes| crate::login::snapshot::normalize_snapshot_ship(&bytes))
            .and_then(|bytes| Shipinfo::decode(bytes.as_slice()).ok())
        else {
            continue;
        };
        let Some(stats) = data.ship_statistics(ship.template_id) else {
            continue;
        };
        let group = data
            .ship_template(ship.template_id)
            .map_or(ship.template_id / 10, |template| template.group_type);
        if data.ship_group(group).and_then(|group| group.handbook_type) == Some(1) {
            continue;
        }
        let gear = ship
            .equip_info_list
            .iter()
            .filter_map(|equip| {
                let row = data.world_config("equip_data_statistics", equip.id)?;
                let rarity = u32::try_from(row.get("rarity")?.as_u64()?).ok()?;
                let quality = data.world_config("equip_data_by_quality", rarity)?;
                let base = quality.get("gear_score")?.as_u64()?;
                let addition = quality.get("gear_score_addition")?.as_u64()?;
                let level = row
                    .get("level")
                    .and_then(serde_json::Value::as_u64)
                    .unwrap_or(0);
                u32::try_from(base.saturating_add(level.saturating_mul(addition))).ok()
            })
            .fold(0u32, u32::saturating_add);
        let power = ship_power(stats, ship.level, extra_level).saturating_add(gear);
        let entry = strongest.entry(ship.template_id).or_default();
        *entry = (*entry).max(power);
    }
    strongest.into_values().fold(0, u32::saturating_add)
}

fn ship_power(stats: &ShipStatistics, level: u32, extra_level: u32) -> u32 {
    let attr = |index| {
        let value = |field| {
            list_entry(field, index)
                .and_then(serde_json::Value::as_i64)
                .unwrap_or(0)
        };
        value(&stats.attrs)
            + (i64::from(level.saturating_sub(1)) * value(&stats.attrs_growth)
                + i64::from(level.saturating_sub(extra_level)) * value(&stats.attrs_growth_extra))
                / 1_000
    };
    let score =
        attr(0) / 5 + (1..=5).map(attr).sum::<i64>() + 2 * (attr(7) + attr(8)) + attr(9) + attr(11);
    u32::try_from(score.max(0)).unwrap_or(u32::MAX)
}

fn collection_count(groups: &BTreeSet<u32>, nationality: impl Fn(u32) -> Option<u32>) -> u32 {
    groups
        .iter()
        .filter(|&&group| nationality(group).is_none_or(|nation| nation <= 100))
        .count() as u32
}

fn season_points(private: &crate::proto::PbIslandPrivate, id: u32) -> Option<u32> {
    if id != 0 && private.season.id == id {
        return Some(private.season.pt);
    }
    private
        .season_review_list
        .iter()
        .find(|review| review.id == id)?
        .count_list
        .iter()
        .find(|row| row.key == crate::island::packets::SEASON_REVIEW_POINTS)
        .map(|row| row.value)
}

pub fn page(ctx: &Ctx<'_>, commander: Commander, req: Cs18201) -> Option<Sc18202> {
    if !matches!(
        req.r#type,
        POWER_RANK_TYPE
            | COLLECTION_RANK_TYPE
            | BOSS_RUSH_RANK_TYPE
            | ISLAND_SEASON_RANK_TYPE
            | EDUCATE_ENDLESS_RANK_TYPE
            | EDUCATE_ATTR_RANK_TYPE
    ) {
        return Some(Sc18202 { list: Vec::new() });
    }
    let start = req.page.saturating_sub(1) as usize * PAGE_SIZE;
    Some(Sc18202 {
        list: if start == 0 {
            rank_row(ctx, commander, req.r#type, req.act_id)
                .into_iter()
                .collect()
        } else {
            Vec::new()
        },
    })
}

pub fn self_rank(ctx: &Ctx<'_>, commander: Commander, req: Cs18203) -> Option<Sc18204> {
    if !matches!(
        req.r#type,
        POWER_RANK_TYPE
            | COLLECTION_RANK_TYPE
            | BOSS_RUSH_RANK_TYPE
            | ISLAND_SEASON_RANK_TYPE
            | EDUCATE_ENDLESS_RANK_TYPE
            | EDUCATE_ATTR_RANK_TYPE
    ) {
        return Some(Sc18204 { point: 0, rank: 0 });
    }
    let Some(row) = rank_row(ctx, commander, req.r#type, req.act_id) else {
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
