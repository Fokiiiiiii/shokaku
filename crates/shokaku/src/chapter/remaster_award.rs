use crate::{
    network::router::Reply,
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{Cs13507, Dropinfo, Remapcount, Sc12042, Sc13508},
};
use prost::Message;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

const INVALID: u32 = 1;
const MAX_RECEIVED: usize = 4096;

pub struct Receive;
impl Packet for Receive {
    const REQUEST: u16 = 13507;
    const RESPONSE: u16 = 13508;
    type Request = Cs13507;
    type Response = Sc13508;
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AwardState {
    #[serde(default, deserialize_with = "deserialize_received")]
    received: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    clears: BTreeMap<String, u32>,
}

fn deserialize_received<'de, D>(deserializer: D) -> Result<BTreeSet<String>, D::Error>
where
    D: Deserializer<'de>,
{
    let received = BTreeSet::<String>::deserialize(deserializer)?;
    if received.len() > MAX_RECEIVED || received.iter().any(|key| key.len() > 40) {
        return Err(serde::de::Error::custom("invalid remaster awards"));
    }
    Ok(received)
}

fn key(act: u32, chapter: u32, pos: u32) -> String {
    format!("{act}:{chapter}:{pos}")
}

fn number(value: &Value) -> Option<u32> {
    u32::try_from(value.as_u64()?).ok()
}

fn entries(
    data: &crate::player::gamedata::GameData,
) -> impl Iterator<Item = (u32, u32, u32, u32, Dropinfo)> + '_ {
    data.world_table("re_map_template")
        .into_iter()
        .flat_map(|rows| rows.values())
        .flat_map(|row| {
            let act = row.get("activity_id").and_then(number).unwrap_or(0);
            row.get("drop_gain")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .enumerate()
                .filter_map(move |(index, gain)| {
                    let kind = number(gain.get(1)?)?;
                    let id = number(gain.get(2)?)?;
                    let max = number(gain.get(3)?)?;
                    (kind != 0 && id != 0 && max != 0).then_some((
                        act,
                        number(gain.get(0)?)?,
                        index as u32 + 1,
                        max,
                        Dropinfo {
                            r#type: kind,
                            id,
                            number: 1,
                        },
                    ))
                })
        })
}

pub(crate) fn record_clear(
    doc: &mut crate::player::document::PlayerDocument,
    data: &crate::player::gamedata::GameData,
    act: u32,
    chapter: u32,
    count: u32,
) {
    if let Some(max) = entries(data)
        .filter(|r| (r.0, r.1) == (act, chapter))
        .map(|r| r.3)
        .max()
    {
        let state = doc.remaster_awards.get_or_insert_with(Default::default);
        let saved = state.clears.entry(key(act, chapter, 0)).or_default();
        *saved = saved.saturating_add(count).min(max);
    }
}

pub(crate) fn progress(
    data: &crate::player::gamedata::GameData,
    state: &AwardState,
) -> Vec<Remapcount> {
    entries(data)
        .filter_map(|(act_id, chapter_id, pos, max, _)| {
            let flag = u32::from(state.received.contains(&key(act_id, chapter_id, pos)));
            let count = if flag != 0 {
                max
            } else {
                state
                    .clears
                    .get(&key(act_id, chapter_id, 0))
                    .copied()
                    .unwrap_or(0)
                    .min(max)
            };
            (count != 0 || flag != 0).then_some(Remapcount {
                chapter_id,
                pos,
                count,
                flag,
                act_id,
            })
        })
        .collect()
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, request: Cs13507) -> Option<Reply<Sc13508>> {
    let Some((_, _, _, max, drop)) = ctx.gamedata.and_then(|data| {
        entries(data).find(|r| (r.0, r.1, r.2) == (request.act_id, request.chapter_id, request.pos))
    }) else {
        return Some(
            Sc13508 {
                result: INVALID,
                drop_list: Vec::new(),
            }
            .into(),
        );
    };
    let (Some(state), Some(snapshot), Some(data)) = (ctx.player_state, ctx.snapshot, ctx.gamedata)
    else {
        return Some(
            Sc13508 {
                result: INVALID,
                drop_list: Vec::new(),
            }
            .into(),
        );
    };
    let ship = if drop.r#type == 4 {
        let highest = snapshot
            .owned_ship_ids()
            .iter()
            .copied()
            .chain(
                ctx.grant
                    .into_iter()
                    .flat_map(|grant| grant.ships.iter().map(|ship| ship.id)),
            )
            .max()
            .unwrap_or(0);
        let template = data.ship_template(drop.id)?;
        let id = state.read(Some(commander.0), |doc| {
            highest
                .max(
                    doc.support_shop
                        .as_ref()
                        .and_then(|support| support.ships.keys().next_back().copied())
                        .unwrap_or(0),
                )
                .checked_add(1)
        })??;
        let mut config = crate::ship::grant::GrantConfig::default();
        config.ships.mode = crate::ship::grant::ShipMode::Groups;
        config.ships.groups = vec![template.group_type];
        config.level = crate::ship::grant::Maximum::Value(1);
        config.intimacy = crate::ship::grant::Maximum::Value(0);
        config.oath = false;
        config.retrofit = crate::ship::grant::Retrofit::None;
        config.strength = crate::ship::grant::Retrofit::None;
        config.id_offset = id.checked_sub(template.group_type)?;
        config.create_time = ctx.clock.unix_seconds();
        let mut ship = crate::ship::grant::build_one(data, &config, drop.id)
            .ok()?
            .ships
            .into_iter()
            .find(|ship| ship.template_id == drop.id)?;
        ship.id = id;
        Some(ship)
    } else {
        None
    };
    let inventory = if matches!(drop.r#type, 1 | 2) {
        Some(crate::inventory::ledger::Inventory::from_login(
            snapshot.payload(11003)?,
            snapshot.payload(15001)?,
        )?)
    } else {
        None
    };
    let result = state.write(Some(commander.0), |doc| {
        let state = doc.remaster_awards.get_or_insert_with(AwardState::default);
        let key = key(request.act_id, request.chapter_id, request.pos);
        if state.received.contains(&key)
            || state.received.len() >= MAX_RECEIVED
            || state
                .clears
                .get(&self::key(request.act_id, request.chapter_id, 0))
                .copied()
                .unwrap_or(0)
                < max
        {
            return Err(());
        }
        match drop.r#type {
            1 | 2 => {
                let ledger = inventory
                    .as_ref()
                    .ok_or(())?
                    .grant(
                        &doc.inventory.clone().unwrap_or_default(),
                        &[crate::inventory::ledger::Drop {
                            kind: crate::inventory::ledger::DropKind::from_lua(drop.r#type),
                            id: drop.id,
                            count: u64::from(drop.number),
                        }],
                    )
                    .map_err(|_| ())?;
                doc.inventory = Some(ledger);
            }
            4 => {
                let ship = ship.as_ref().ok_or(())?;
                let support = doc.support_shop.get_or_insert_with(Default::default);
                if support.ships.contains_key(&ship.id) || support.ships.len() >= 4096 {
                    return Err(());
                }
                support.ships.insert(ship.id, ship.encode_to_vec());
            }
            _ => return Err(()),
        }
        state.received.insert(key);
        Ok(())
    })?;
    Some(match result {
        Ok(()) => {
            let response = Sc13508 {
                result: 0,
                drop_list: vec![drop],
            };
            if let Some(ship) = ship.as_ref() {
                Reply::from(response).with_push(
                    12042,
                    &Sc12042 {
                        ship_list: vec![ship.clone()],
                    },
                )
            } else {
                Reply::from(response)
            }
        }
        Err(_) => Reply::from(Sc13508 {
            result: INVALID,
            drop_list: Vec::new(),
        }),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn award_keys_are_scoped_by_activity_chapter_and_position() {
        let mut state = AwardState::default();
        state.received.insert(key(0, 2100016, 1));
        assert!(state.received.contains(&key(0, 2100016, 1)));
        assert!(!state.received.contains(&key(0, 2100016, 2)));
        let restored: AwardState =
            serde_json::from_slice(&serde_json::to_vec(&state).unwrap()).unwrap();
        assert_eq!(restored.received, state.received);
    }

    #[test]
    fn clear_count_and_claimed_status_survive_reload() {
        let Ok(path) = std::env::var("SHOKAKU_TEST_GAMEDATA") else {
            return;
        };
        let data = crate::player::gamedata::GameData::load(path).unwrap();
        let mut doc = crate::player::document::PlayerDocument::default();
        record_clear(&mut doc, &data, 0, 2100016, 2);
        let state = doc.remaster_awards.as_mut().unwrap();
        let pending = progress(&data, state);
        assert_eq!((pending[0].count, pending[0].flag), (2, 0));
        state.received.insert(key(0, 2100016, 1));
        let restored: AwardState =
            serde_json::from_slice(&serde_json::to_vec(&state).unwrap()).unwrap();
        let rows = progress(&data, &restored);
        assert_eq!(
            (rows[0].count, rows[0].flag, rows[0].chapter_id),
            (60, 1, 2100016)
        );
    }
}
