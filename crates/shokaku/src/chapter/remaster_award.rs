use crate::{
    network::router::Reply,
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{Cs13507, Dropinfo, Sc12042, Sc13508},
};
use prost::Message;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;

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

fn entries(value: &Value) -> Option<Vec<&Value>> {
    value.as_array().map(|values| values.iter().collect())
}

fn award(ctx: &Ctx<'_>, request: &Cs13507) -> Option<Dropinfo> {
    let rows = ctx.gamedata?.world_table("re_map_template")?;
    for row in rows.values() {
        let act = row.get("activity_id").and_then(number).unwrap_or(0);
        if act != request.act_id {
            continue;
        }
        let config_data = entries(row.get("config_data")?)?;
        if !config_data
            .iter()
            .any(|id| number(id) == Some(request.chapter_id))
        {
            continue;
        }
        let gains = entries(row.get("drop_gain")?)?;
        let gain = gains.get(request.pos.checked_sub(1)? as usize)?;
        let values = entries(gain)?;
        let kind = number(*values.get(1)?)?;
        let id = number(*values.get(2)?)?;
        if kind == 0 || id == 0 {
            return None;
        }
        return Some(Dropinfo {
            r#type: kind,
            id,
            number: 1,
        });
    }
    None
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, request: Cs13507) -> Option<Reply<Sc13508>> {
    let Some(drop) = award(ctx, &request) else {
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
        if state.received.contains(&key) || state.received.len() >= MAX_RECEIVED {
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
}
