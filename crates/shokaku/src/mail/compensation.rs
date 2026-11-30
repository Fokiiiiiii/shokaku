use crate::{
    inventory::ledger::{Drop, DropKind, Inventory},
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{Cs30102, Cs30104, Dropinfo, Sc30103, Sc30105, TimeRewardInfo},
};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const MAX_REWARDS: usize = 5000;
const INVALID_REQUEST: u32 = 1;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompensationState {
    pub rewards: BTreeMap<u32, Vec<u8>>,
}

impl CompensationState {
    pub fn valid(&self) -> bool {
        self.rewards.len() <= MAX_REWARDS
            && self.rewards.iter().all(|(id, bytes)| {
                *id != 0
                    && bytes.len() <= 65536
                    && crate::wire::has_fields(
                        bytes,
                        <TimeRewardInfo as crate::packet::Required>::REQUIRED,
                    )
                    && TimeRewardInfo::decode(bytes.as_slice()).is_ok_and(|reward| {
                        reward.id == *id && valid_drops(&reward.attachment_list)
                    })
            })
    }
}

fn valid_drops(drops: &[Dropinfo]) -> bool {
    drops
        .iter()
        .all(|drop| (1..=2).contains(&drop.r#type) && drop.id != 0 && drop.number != 0)
}

pub struct List;
impl Packet for List {
    const REQUEST: u16 = 30102;
    const RESPONSE: u16 = 30103;
    type Request = Cs30102;
    type Response = Sc30103;
}

pub struct Claim;
impl Packet for Claim {
    const REQUEST: u16 = 30104;
    const RESPONSE: u16 = 30105;
    type Request = Cs30104;
    type Response = Sc30105;
}

fn list(state: Option<&CompensationState>, now: u32) -> Option<Sc30103> {
    let time_reward_list = state
        .into_iter()
        .flat_map(|state| state.rewards.values())
        .map(|bytes| TimeRewardInfo::decode(bytes.as_slice()).ok())
        .collect::<Option<Vec<_>>>()?
        .into_iter()
        .filter(|reward| reward.timestamp > now)
        .collect();
    Some(Sc30103 { time_reward_list })
}

fn drops(reward: &TimeRewardInfo) -> Option<Vec<Drop>> {
    reward
        .attachment_list
        .iter()
        .map(|item| {
            Some(Drop {
                kind: match item.r#type {
                    1 => DropKind::Resource,
                    2 => DropKind::Item,
                    _ => return None,
                },
                id: item.id,
                count: u64::from(item.number),
            })
        })
        .collect()
}

fn drop_infos(drops: &[Drop]) -> Option<Vec<Dropinfo>> {
    drops
        .iter()
        .map(|drop| {
            Some(Dropinfo {
                r#type: match drop.kind {
                    DropKind::Resource => 1,
                    DropKind::Item => 2,
                    DropKind::Unsupported(_) => return None,
                },
                id: drop.id,
                number: u32::try_from(drop.count).ok()?,
            })
        })
        .collect()
}

fn claim(
    state: &mut CompensationState,
    reward_id: u32,
    now: u32,
    inventory: &Inventory,
    ledger: &mut crate::inventory::ledger::Ledger,
) -> Result<Sc30105, u32> {
    let Some(bytes) = state.rewards.get(&reward_id) else {
        return Err(INVALID_REQUEST);
    };
    let mut reward = TimeRewardInfo::decode(bytes.as_slice()).map_err(|_| INVALID_REQUEST)?;
    if reward.timestamp <= now || reward.attach_flag != 0 {
        return Err(INVALID_REQUEST);
    }
    if !valid_drops(&reward.attachment_list) {
        return Err(INVALID_REQUEST);
    }
    let reward_drops = drops(&reward).ok_or(INVALID_REQUEST)?;
    let next_ledger = inventory
        .grant(ledger, &reward_drops)
        .map_err(|_| INVALID_REQUEST)?;
    let response_drops = drop_infos(&reward_drops).ok_or(INVALID_REQUEST)?;
    reward.attach_flag = 1;
    state.rewards.insert(reward_id, reward.encode_to_vec());
    *ledger = next_ledger;
    let (number, max_timestamp) = counts(state, now).ok_or(INVALID_REQUEST)?;
    Ok(Sc30105 {
        result: 0,
        drop_list: response_drops,
        number,
        max_timestamp,
    })
}

pub(crate) fn login_notification(
    state: &CompensationState,
    now: u32,
) -> Option<crate::proto::Sc30101> {
    let (number, max_timestamp) = counts(state, now)?;
    Some(crate::proto::Sc30101 {
        number,
        max_timestamp,
    })
}

fn counts(state: &CompensationState, now: u32) -> Option<(u32, u32)> {
    let mut number = 0u32;
    let mut max_timestamp = 0u32;
    for bytes in state.rewards.values() {
        let reward = TimeRewardInfo::decode(bytes.as_slice()).ok()?;
        if reward.timestamp > now {
            max_timestamp = max_timestamp.max(reward.timestamp);
            if reward.attach_flag == 0 {
                number = number.checked_add(1)?;
            }
        }
    }
    Some((number, max_timestamp))
}

pub fn list_route(ctx: &Ctx<'_>, commander: Commander, req: Cs30102) -> Option<Sc30103> {
    if req.r#type != 0 {
        return None;
    }
    ctx.player_state?.read(Some(commander.0), |doc| {
        list(doc.compensation.as_ref(), ctx.clock.unix_seconds())
    })?
}

pub fn claim_route(ctx: &Ctx<'_>, commander: Commander, req: Cs30104) -> Option<Sc30105> {
    if req.reward_id == 0 {
        return None;
    }
    let state = ctx.player_state?;
    let snapshot = ctx.snapshot?;
    let base = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    let result = state.write(Some(commander.0), |doc| {
        let mut compensation = doc.compensation.clone().unwrap_or_default();
        let mut ledger = doc.inventory.clone().unwrap_or_default();
        let response = claim(
            &mut compensation,
            req.reward_id,
            ctx.clock.unix_seconds(),
            &base,
            &mut ledger,
        );
        if response.is_ok() {
            doc.compensation = Some(compensation);
            doc.inventory = Some(ledger);
        }
        response
    });
    match result {
        Some(Ok(response)) => Some(response),
        Some(Err(crate::player::store::StoreError::Rejected(code))) => Some(Sc30105 {
            result: code,
            drop_list: Vec::new(),
            number: 0,
            max_timestamp: 0,
        }),
        Some(Err(crate::player::store::StoreError::Persist(_))) | None => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reward(id: u32, timestamp: u32, attach_flag: u32) -> Vec<u8> {
        TimeRewardInfo {
            id,
            timestamp,
            title: "title".into(),
            text: "text".into(),
            attachment_list: vec![Dropinfo {
                r#type: 2,
                id: 200,
                number: 3,
            }],
            attach_flag,
            send_time: 1,
        }
        .encode_to_vec()
    }

    #[test]
    fn list_filters_expired_rewards_and_preserves_id_order() {
        let state = CompensationState {
            rewards: [(9, reward(9, 20, 0)), (4, reward(4, 10, 0))]
                .into_iter()
                .collect(),
        };
        assert_eq!(
            list(Some(&state), 10),
            Some(Sc30103 {
                time_reward_list: vec![TimeRewardInfo {
                    id: 9,
                    timestamp: 20,
                    title: "title".into(),
                    text: "text".into(),
                    attachment_list: vec![Dropinfo {
                        r#type: 2,
                        id: 200,
                        number: 3,
                    }],
                    attach_flag: 0,
                    send_time: 1,
                }]
            })
        );
    }

    #[test]
    fn claim_grants_once_and_updates_unclaimed_count() {
        let mut state = CompensationState {
            rewards: [(9, reward(9, 20, 0))].into_iter().collect(),
        };
        let inventory = Inventory::default();
        let mut ledger = crate::inventory::ledger::Ledger::default();
        assert_eq!(
            claim(&mut state, 9, 10, &inventory, &mut ledger)
                .unwrap()
                .number,
            0
        );
        assert_eq!(inventory.effective(&ledger).balance(DropKind::Item, 200), 3);
        assert_eq!(
            claim(&mut state, 9, 10, &inventory, &mut ledger),
            Err(INVALID_REQUEST)
        );
    }
}
