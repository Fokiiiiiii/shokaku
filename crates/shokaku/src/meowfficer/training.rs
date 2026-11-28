use crate::{
    inventory::ledger::{Cost, DropKind, Inventory, Ledger},
    meowfficer::build::initial_state,
    meowfficer::economy as meowfficer_economy,
    meowfficer::overview as meowfficer,
    network::router::{Commander, Ctx, Reply},
    player::document::{Meowfficer, MeowfficerState},
    proto::{Cs25014, Sc25001, Sc25015},
};
use prost::Message;

const RESET_COSTS: [u64; 6] = [3000, 5600, 7800, 9600, 11000, 12000];

fn reset(
    state: &mut MeowfficerState,
    inventory: &Inventory,
    ledger: &Ledger,
    id: u32,
    now: u32,
    region: &str,
    costs: &[u64],
) -> Result<(Ledger, Meowfficer), ()> {
    let cat = state.commanders.get_mut(&id).ok_or(())?;
    if cat.ability_time != 0
        && meowfficer_economy::day(cat.ability_time, region) >= meowfficer_economy::day(now, region)
    {
        return Err(());
    }
    let mut current = cat.ability.clone();
    let mut origin = cat.ability_origin.clone();
    current.sort_unstable();
    origin.sort_unstable();
    if current == origin {
        return Err(());
    }
    let cost = *costs
        .get(cat.used_pt.checked_sub(1).ok_or(())? as usize)
        .ok_or(())?;
    let ledger = inventory
        .spend(
            ledger,
            &[Cost {
                kind: DropKind::Resource,
                id: 1,
                count: cost,
            }],
        )
        .map_err(|_| ())?;
    cat.ability.clone_from(&cat.ability_origin);
    cat.talent_choices.clear();
    cat.used_pt = 0;
    cat.ability_time = now;
    Ok((ledger, cat.clone()))
}

fn reset_costs(data: Option<&crate::player::gamedata::GameData>) -> Vec<u64> {
    data.and_then(|data| data.gameset("commander_skill_reset_cost"))
        .and_then(|entry| entry.description.as_ref())
        .and_then(parse_reset_costs)
        .unwrap_or_else(|| RESET_COSTS.to_vec())
}

fn parse_reset_costs(description: &serde_json::Value) -> Option<Vec<u64>> {
    crate::player::gamedata::value_entries_from(description.clone())
        .ok()
        .and_then(|rows| rows.into_iter().next())
        .and_then(|row| crate::player::gamedata::value_entries_from(row).ok())
        .and_then(|row| {
            row.iter()
                .map(serde_json::Value::as_u64)
                .collect::<Option<Vec<_>>>()
        })
        .filter(|costs| !costs.is_empty())
}

pub fn reset_route(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: Cs25014,
) -> Option<Reply<Sc25015>> {
    let snapshot = ctx.snapshot?;
    let inventory = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    let base = initial_state(Sc25001::decode(snapshot.payload(25001)?).ok()?);
    let costs = reset_costs(ctx.gamedata);
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc.meowfficer.clone().unwrap_or(base);
        let (ledger, cat) = reset(
            &mut state,
            &inventory,
            &doc.inventory.clone().unwrap_or_default(),
            request.commanderid,
            ctx.clock.unix_seconds(),
            &doc.region,
            &costs,
        )?;
        doc.meowfficer = Some(state);
        doc.inventory = Some(ledger);
        Ok::<_, ()>(cat)
    })?;
    Some(match result {
        Ok(cat) => Reply::from(Sc25015 { result: 0 })
            .with_push(25039, &meowfficer::push_for(&[(request.commanderid, cat)])),
        Err(_) => Reply::from(Sc25015 { result: 1 }),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proto::{Resource, Sc11003, Sc15001};
    #[test]
    fn reset_reads_extracted_lua_cost_table() {
        let description = serde_json::json!({"1": {"1": 1234, "2": 2345}});
        assert_eq!(parse_reset_costs(&description).unwrap(), [1234, 2345]);
    }
    #[test]
    fn reset_uses_configured_costs_and_fallback() {
        let costs = parse_reset_costs(&serde_json::json!([[1234, 2345]])).unwrap();
        assert_eq!(costs, [1234, 2345]);
        assert_eq!(reset_costs(None), RESET_COSTS);
        let inventory = Inventory::from_login(
            &Sc11003 {
                resource_list: vec![Resource {
                    r#type: 1,
                    num: 5000,
                }],
                ..Default::default()
            }
            .encode_to_vec(),
            &Sc15001::default().encode_to_vec(),
        )
        .unwrap();
        let mut state = MeowfficerState::default();
        state.commanders.insert(
            7,
            Meowfficer {
                ability: vec![102],
                ability_origin: vec![101],
                used_pt: 1,
                ..Default::default()
            },
        );
        let (ledger, _) = reset(
            &mut state,
            &inventory,
            &Ledger::default(),
            7,
            54_000,
            "JP",
            &costs,
        )
        .unwrap();
        assert_eq!(
            inventory.effective(&ledger).balance(DropKind::Resource, 1),
            3766
        );
    }

    #[test]
    fn reset_spends_and_observes_server_day() {
        let inventory = Inventory::from_login(
            &Sc11003 {
                resource_list: vec![Resource {
                    r#type: 1,
                    num: 6000,
                }],
                ..Default::default()
            }
            .encode_to_vec(),
            &Sc15001::default().encode_to_vec(),
        )
        .unwrap();
        let mut state = MeowfficerState::default();
        state.commanders.insert(
            7,
            Meowfficer {
                template_id: 1,
                ability: vec![102, 201],
                ability_origin: vec![101],
                talent_choices: vec![103],
                used_pt: 1,
                ..Default::default()
            },
        );
        let (ledger, cat) = reset(
            &mut state,
            &inventory,
            &Ledger::default(),
            7,
            54_000,
            "JP",
            &RESET_COSTS,
        )
        .unwrap();
        assert_eq!(cat.ability, vec![101]);
        assert!(cat.talent_choices.is_empty());
        assert!(state.commanders[&7].talent_choices.is_empty());
        assert_eq!(cat.used_pt, 0);
        assert_eq!(
            inventory.effective(&ledger).balance(DropKind::Resource, 1),
            3000
        );
        let cat = state.commanders.get_mut(&7).unwrap();
        cat.ability.push(201);
        cat.used_pt = 1;
        assert!(
            reset(
                &mut state,
                &inventory,
                &ledger,
                7,
                140_399,
                "JP",
                &RESET_COSTS
            )
            .is_err()
        );
        assert!(
            reset(
                &mut state,
                &inventory,
                &ledger,
                7,
                140_400,
                "JP",
                &RESET_COSTS
            )
            .is_ok()
        );
    }
}
