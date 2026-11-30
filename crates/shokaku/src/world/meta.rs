use crate::{packet::Packet, proto};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

const WORLD_ACHIEVE_MAX_ENTRANCES: usize = 256;
const WORLD_ACHIEVE_MAX_STARS: usize = 8;
const META_GROUP_LIMIT: usize = 256;
const META_TARGET_LIMIT: usize = 64;

fn sequence(value: &Value) -> Option<Vec<&Value>> {
    match value {
        Value::Array(values) => Some(values.iter().collect()),
        Value::Object(values) => {
            let mut values = values
                .iter()
                .map(|(key, value)| Some((key.parse::<u32>().ok()?, value)))
                .collect::<Option<Vec<_>>>()?;
            values.sort_by_key(|(index, _)| *index);
            Some(values.into_iter().map(|(_, value)| value).collect())
        }
        _ => None,
    }
}

fn number(value: &Value) -> Option<u32> {
    u32::try_from(value.as_u64()?).ok()
}

fn meta_targets(row: &Value) -> Option<Vec<u32>> {
    sequence(row.get("target")?)?
        .into_iter()
        .map(number)
        .collect()
}

fn meta_drops(row: &Value, first: usize, end: usize) -> Option<Vec<proto::Dropinfo>> {
    sequence(row.get("award_display")?)?
        .get(first..end)?
        .iter()
        .map(|entry| {
            let fields = sequence(entry)?;
            Some(proto::Dropinfo {
                r#type: number(fields.first()?)?,
                id: number(fields.get(1)?)?,
                number: number(fields.get(2)?)?,
            })
        })
        .collect()
}

fn world_star_drop(row: &Value, requested_star: u32) -> Option<proto::Dropinfo> {
    sequence(row.get("target_drop_show")?)?
        .into_iter()
        .find_map(|entry| {
            let fields = sequence(entry)?;
            if number(fields.first()?)? != requested_star {
                return None;
            }
            let drop = sequence(fields.get(1)?)?;
            Some(proto::Dropinfo {
                r#type: number(drop.first()?)?,
                id: number(drop.get(1)?)?,
                number: number(drop.get(2)?)?,
            })
        })
}

fn grant_drops(
    ctx: &crate::network::router::Ctx<'_>,
    document: &mut crate::player::document::PlayerDocument,
    drops: &[proto::Dropinfo],
) -> Option<Vec<proto::Shipinfo>> {
    if drops.is_empty() {
        return Some(Vec::new());
    }
    for drop in drops.iter().filter(|drop| drop.r#type == 12) {
        let world = document.world.as_mut()?;
        let count = world.world_items.entry(drop.id).or_default();
        *count = count.checked_add(drop.number)?;
    }
    let snapshot = ctx.snapshot?;
    let inventory = crate::inventory::ledger::Inventory::from_login(
        &snapshot.frame(11003)?.payload,
        &snapshot.frame(15001)?.payload,
    )?;
    let ledger = document.inventory.clone().unwrap_or_default();
    let converted = drops
        .iter()
        .filter(|drop| !matches!(drop.r#type, 4 | 12))
        .map(|drop| crate::inventory::ledger::Drop {
            kind: crate::inventory::ledger::DropKind::from_lua(drop.r#type),
            id: drop.id,
            count: u64::from(drop.number),
        })
        .collect::<Vec<_>>();
    document.inventory = Some(inventory.grant(&ledger, &converted).ok()?);
    let mut ships = Vec::new();
    for reward in drops.iter().filter(|drop| drop.r#type == 4) {
        ships.extend(
            crate::activity::operations::grant_reward_ships(
                ctx,
                document,
                reward.id,
                reward.number,
            )
            .ok()?,
        );
    }
    Some(ships)
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorldMetaState {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub world_claimed_stars: BTreeMap<u32, Vec<u32>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub meta_points: BTreeMap<u32, u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub meta_claimed_targets: BTreeMap<u32, Vec<u32>>,
}

impl WorldMetaState {
    pub fn valid(&self) -> bool {
        self.world_claimed_stars.len() <= WORLD_ACHIEVE_MAX_ENTRANCES
            && self.world_claimed_stars.iter().all(|(id, stars)| {
                *id != 0
                    && !stars.is_empty()
                    && stars.len() <= WORLD_ACHIEVE_MAX_STARS
                    && stars.iter().all(|star| *star != 0)
                    && stars
                        .iter()
                        .enumerate()
                        .all(|(i, star)| !stars[..i].contains(star))
            })
            && self.meta_points.len() <= META_GROUP_LIMIT
            && self.meta_points.iter().all(|(group, _)| *group != 0)
            && self.meta_claimed_targets.len() <= META_GROUP_LIMIT
            && self.meta_claimed_targets.iter().all(|(group, targets)| {
                *group != 0
                    && targets.len() <= META_TARGET_LIMIT
                    && targets.iter().all(|target| *target != 0)
                    && targets
                        .iter()
                        .enumerate()
                        .all(|(i, target)| !targets[..i].contains(target))
            })
    }
}

pub struct WorldBossType;
impl Packet for WorldBossType {
    const REQUEST: u16 = 33509;
    const RESPONSE: u16 = 33510;
    type Request = proto::Cs33509;
    type Response = proto::Sc33510;
}

pub struct WorldAchieve;
impl Packet for WorldAchieve {
    const REQUEST: u16 = 33602;
    const RESPONSE: u16 = 33603;
    type Request = proto::Cs33602;
    type Response = proto::Sc33603;
}

pub struct MetaPointData;
impl Packet for MetaPointData {
    const REQUEST: u16 = 34001;
    const RESPONSE: u16 = 34002;
    type Request = proto::Cs34001;
    type Response = proto::Sc34002;
}

pub struct MetaPointAward;
impl Packet for MetaPointAward {
    const REQUEST: u16 = 34003;
    const RESPONSE: u16 = 34004;
    type Request = proto::Cs34003;
    type Response = proto::Sc34004;
}

pub fn boss_type(
    _ctx: &crate::network::router::Ctx<'_>,
    _commander: crate::network::router::Commander,
    _request: proto::Cs33509,
) -> Option<proto::Sc33510> {
    Some(proto::Sc33510 { result: 0 })
}

pub fn achieve(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs33602,
) -> Option<proto::Sc33603> {
    let Some(gamedata) = ctx.gamedata else {
        return Some(proto::Sc33603 {
            result: 1,
            drops: Vec::new(),
        });
    };
    let Some(state) = ctx.player_state else {
        return Some(proto::Sc33603 {
            result: 1,
            drops: Vec::new(),
        });
    };
    let mut valid = !request.list.is_empty() && request.list.len() <= WORLD_ACHIEVE_MAX_ENTRANCES;
    let mut drops = Vec::new();
    for target in &request.list {
        let Some(config) = gamedata.world_config("world_chapter_colormask", target.id) else {
            valid = false;
            break;
        };
        if target.star_list.is_empty() || target.star_list.len() > WORLD_ACHIEVE_MAX_STARS {
            valid = false;
            break;
        }
        for star in &target.star_list {
            let Some(drop) = world_star_drop(config, *star) else {
                valid = false;
                break;
            };
            drops.push(drop);
        }
    }
    if !valid {
        return Some(proto::Sc33603 {
            result: 1,
            drops: Vec::new(),
        });
    }
    let updated = state.write(Some(commander.0), |document| {
        let progress = document
            .world_meta
            .get_or_insert_with(WorldMetaState::default);
        if progress.world_claimed_stars.len() + request.list.len() > WORLD_ACHIEVE_MAX_ENTRANCES {
            valid = false;
            return Err(());
        }
        for target in &request.list {
            if target.id == 0
                || target.star_list.is_empty()
                || target.star_list.len() > WORLD_ACHIEVE_MAX_STARS
            {
                valid = false;
                return Err(());
            }
            let Some(existing) = progress.world_claimed_stars.get(&target.id) else {
                continue;
            };
            if target.star_list.iter().any(|star| existing.contains(star)) {
                valid = false;
                return Err(());
            }
        }
        for target in &request.list {
            let claimed = progress.world_claimed_stars.entry(target.id).or_default();
            for star in &target.star_list {
                if *star == 0 || claimed.contains(star) {
                    valid = false;
                    return Err(());
                }
                claimed.push(*star);
            }
            claimed.sort_unstable();
            claimed.dedup();
        }
        if grant_drops(ctx, document, &drops).is_none() {
            return Err(());
        }
        Ok::<_, ()>(())
    })?;
    Some(proto::Sc33603 {
        result: u32::from(!valid || updated.is_err()),
        drops: if updated.is_ok() { drops } else { Vec::new() },
    })
}

pub fn meta_point_data(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs34001,
) -> Option<proto::Sc34002> {
    let Some(gamedata) = ctx.gamedata else {
        return Some(proto::Sc34002 {
            meta_ship_list: Vec::new(),
        });
    };
    let entries = ctx.player_state?.read(Some(commander.0), |document| {
        request
            .group_id
            .iter()
            .copied()
            .filter_map(|group_id| {
                let config = gamedata.world_config("ship_strengthen_meta", group_id)?;
                if number(config.get("type")?)? != 1 {
                    return None;
                }
                let progress = document.world_meta.as_ref();
                Some(proto::MetaShipInfo {
                    group_id,
                    pt: progress
                        .and_then(|value| value.meta_points.get(&group_id))
                        .copied()
                        .unwrap_or(0),
                    fetch_list: progress
                        .and_then(|value| value.meta_claimed_targets.get(&group_id))
                        .cloned()
                        .unwrap_or_default(),
                })
            })
            .collect::<Vec<_>>()
    })?;
    Some(proto::Sc34002 {
        meta_ship_list: entries,
    })
}

pub fn meta_point_award(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs34003,
) -> Option<crate::network::router::Reply<proto::Sc34004>> {
    let failure = || {
        proto::Sc34004 {
            result: 1,
            drop_list: Vec::new(),
        }
        .into()
    };
    let config = ctx
        .gamedata
        .and_then(|data| data.world_config("ship_strengthen_meta", request.group_id));
    let Some(config) = config.filter(|row| row.get("type").and_then(number) == Some(1)) else {
        return Some(failure());
    };
    let targets = meta_targets(config)?;
    let Some(target_index) = targets
        .iter()
        .position(|target| *target == request.target_pt)
    else {
        return Some(failure());
    };
    let Some(state) = ctx.player_state else {
        return Some(failure());
    };
    let updated = state.write(Some(commander.0), |document| {
        let Some(award_count) = config
            .get("award_display")
            .and_then(sequence)
            .map(|v| v.len())
        else {
            return Err(());
        };
        let progress = document
            .world_meta
            .get_or_insert_with(WorldMetaState::default);
        let points = progress
            .meta_points
            .get(&request.group_id)
            .copied()
            .unwrap_or(0);
        let claimed = progress
            .meta_claimed_targets
            .get(&request.group_id)
            .cloned()
            .unwrap_or_default();
        let mut level = 0;
        while level < claimed.len() && level < targets.len() && claimed[level] == targets[level] {
            level += 1;
        }
        if request.target_pt > points
            || target_index < level
            || target_index >= award_count
            || claimed.len() >= META_TARGET_LIMIT
            || progress.meta_points.len() > META_GROUP_LIMIT
        {
            return Err(());
        }
        let Some(rewards) = meta_drops(config, level, target_index + 1) else {
            return Err(());
        };
        let ships = grant_drops(ctx, document, &rewards).ok_or(())?;
        let claimed = document
            .world_meta
            .as_mut()
            .expect("state initialized above")
            .meta_claimed_targets
            .entry(request.group_id)
            .or_default();
        claimed.extend_from_slice(&targets[level..=target_index]);
        Ok::<_, ()>((rewards, ships))
    })?;
    Some(match updated {
        Ok((drop_list, ships)) => crate::activity::operations::with_ships(
            proto::Sc34004 {
                result: 0,
                drop_list,
            }
            .into(),
            ships,
        ),
        Err(_) => failure(),
    })
}
