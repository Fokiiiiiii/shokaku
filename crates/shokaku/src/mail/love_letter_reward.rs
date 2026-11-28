use crate::{
    inventory::ledger::{Drop, DropKind, Inventory, Ledger},
    mail::love_letter_data::LoveLetterState,
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{Cs12402, Dropinfo, Sc12403},
};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

pub struct Reward;
impl Packet for Reward {
    const REQUEST: u16 = 12402;
    const RESPONSE: u16 = 12403;
    type Request = Cs12402;
    type Response = Sc12403;
}

fn entries(value: &Value) -> Option<Vec<&Value>> {
    match value {
        Value::Array(values) => Some(values.iter().collect()),
        Value::Object(values) => {
            let mut result = values
                .iter()
                .map(|(key, value)| Some((key.parse::<u32>().ok()?, value)))
                .collect::<Option<Vec<_>>>()?;
            result.sort_by_key(|(key, _)| *key);
            Some(result.into_iter().map(|(_, value)| value).collect())
        }
        _ => None,
    }
}

fn claim(
    state: &mut LoveLetterState,
    config: &BTreeMap<u32, Value>,
    inventory: &Inventory,
    ledger: &Ledger,
    ids: &[u32],
) -> Result<(Ledger, Vec<Dropinfo>), ()> {
    let total: u64 = state
        .medals
        .values()
        .map(|medal| u64::from(medal.level))
        .sum();
    let mut seen = BTreeSet::new();
    let mut drops = Vec::new();
    let mut response = Vec::new();
    if ids.len() > 100_000 {
        return Err(());
    }
    for id in ids {
        let row = config.get(id).ok_or(())?;
        if !seen.insert(*id)
            || state.rewarded.contains(id)
            || row.get("total_level").and_then(Value::as_u64).ok_or(())? > total
        {
            return Err(());
        }
        for raw in entries(row.get("show_reward").ok_or(())?).ok_or(())? {
            let values = entries(raw).ok_or(())?;
            if values.len() != 3 {
                return Err(());
            }
            let number = |i: usize| {
                values[i]
                    .as_u64()
                    .and_then(|v| u32::try_from(v).ok())
                    .ok_or(())
            };
            let (kind, item, count) = (number(0)?, number(1)?, number(2)?);
            drops.push(Drop {
                kind: DropKind::from_lua(kind),
                id: item,
                count: u64::from(count),
            });
            response.push(Dropinfo {
                r#type: kind,
                id: item,
                number: count,
            });
        }
    }
    if state.rewarded.len().saturating_add(seen.len()) > 100_000 {
        return Err(());
    }
    let next = inventory.grant(ledger, &drops).map_err(|_| ())?;
    state.rewarded.extend(seen);
    Ok((next, response))
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, req: Cs12402) -> Option<Sc12403> {
    let snapshot = ctx.snapshot?;
    let inventory = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    let config = &ctx.gamedata?.love_letter_rewards;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc.love_letter.clone().unwrap_or_default();
        let (ledger, drops) = claim(
            &mut state,
            config,
            &inventory,
            &doc.inventory.clone().unwrap_or_default(),
            &req.id_list,
        )?;
        doc.love_letter = Some(state);
        doc.inventory = Some(ledger);
        Ok::<_, ()>(drops)
    })?;
    Some(match result {
        Ok(drop_list) => Sc12403 {
            result: 0,
            drop_list,
        },
        Err(_) => Sc12403 {
            result: 1,
            drop_list: vec![],
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        mail::love_letter_data::Medal,
        proto::{Sc11003, Sc15001},
    };
    use prost::Message;
    #[test]
    fn love_letter_reward_claim_is_atomic_and_once_only() {
        let inv = Inventory::from_login(
            &Sc11003::default().encode_to_vec(),
            &Sc15001::default().encode_to_vec(),
        )
        .unwrap();
        let mut state = LoveLetterState::default();
        state.medals.insert(1, Medal { exp: 0, level: 5 });
        let config = BTreeMap::from([
            (
                101,
                serde_json::json!({"total_level":5,"show_reward":{"1":{"1":2,"2":15006,"3":1}}}),
            ),
            (
                102,
                serde_json::json!({"total_level":10,"show_reward":[[2,15006,1]]}),
            ),
        ]);
        assert!(claim(&mut state, &config, &inv, &Ledger::default(), &[101, 102]).is_err());
        assert!(state.rewarded.is_empty());
        assert!(claim(&mut state, &config, &inv, &Ledger::default(), &[101, 101]).is_err());
        let (ledger, drops) = claim(&mut state, &config, &inv, &Ledger::default(), &[101]).unwrap();
        assert_eq!(drops[0].id, 15006);
        assert_eq!(inv.effective(&ledger).balance(DropKind::Item, 15006), 1);
        assert!(claim(&mut state, &config, &inv, &ledger, &[101]).is_err());
    }
}
