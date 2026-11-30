use crate::{
    inventory::ledger::{Cost, Drop, DropKind, Inventory},
    network::router::{Commander, Ctx, Reply},
    packet::Packet,
    proto::{Cs11013, Resource, Sc11003, Sc11004, Sc11014},
};
use prost::Message;

const INVALID_OPERATION: u32 = 1;
const DATABASE_ERROR: u32 = 11;
const SYSTEM_ERROR: u32 = 12;
const FULL_RESOURCE_BAG: u32 = 111;

pub struct HarvestResource;

impl Packet for HarvestResource {
    const REQUEST: u16 = 11013;
    const RESPONSE: u16 = 11014;
    type Request = Cs11013;
    type Response = Sc11014;
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, request: Cs11013) -> Option<Reply<Sc11014>> {
    let (resource_id, field_id, technology_group) = match request.r#type {
        1 => (1, 7, 2),
        2 => (2, 5, 3),
        _ => {
            return Some(
                Sc11014 {
                    result: INVALID_OPERATION,
                }
                .into(),
            );
        }
    };
    if request.number != 0 {
        return Some(
            Sc11014 {
                result: INVALID_OPERATION,
            }
            .into(),
        );
    }
    let (Some(snapshot), Some(state)) = (ctx.snapshot, ctx.player_state) else {
        return Some(
            Sc11014 {
                result: DATABASE_ERROR,
            }
            .into(),
        );
    };
    let Some(gamedata) = ctx.gamedata else {
        return Some(
            Sc11014 {
                result: SYSTEM_ERROR,
            }
            .into(),
        );
    };
    let Some(player_frame) = snapshot.frame(11003) else {
        return Some(
            Sc11014 {
                result: DATABASE_ERROR,
            }
            .into(),
        );
    };
    let Some(items_frame) = snapshot.frame(15001) else {
        return Some(
            Sc11014 {
                result: DATABASE_ERROR,
            }
            .into(),
        );
    };
    let Some(player) = Sc11003::decode(player_frame.payload.as_slice()).ok() else {
        return Some(
            Sc11014 {
                result: DATABASE_ERROR,
            }
            .into(),
        );
    };
    let Some(base_limit) = gamedata.resource_limit(player.level, resource_id) else {
        return Some(
            Sc11014 {
                result: SYSTEM_ERROR,
            }
            .into(),
        );
    };
    let result = state.write(Some(commander.0), |doc| {
        let bonus = doc
            .guild_weekly_technology
            .as_ref()
            .and_then(|technology| technology.technology_levels.get(&technology_group))
            .and_then(|&id| gamedata.world_config("guild_technology_template", id))
            .and_then(|row| row.get("num")?.as_u64())
            .and_then(|num| u32::try_from(num).ok())
            .unwrap_or_default();
        let limit = u64::from(base_limit.saturating_add(bonus));
        let base = Inventory::from_login(&player_frame.payload, &items_frame.payload)
            .ok_or(DATABASE_ERROR)?;
        let ledger = doc.inventory.clone().unwrap_or_default();
        let current = base.effective(&ledger);
        let balance = current.balance(DropKind::Resource, resource_id);
        if balance >= limit {
            return Err(FULL_RESOURCE_BAG);
        }
        let amount = current
            .balance(DropKind::Resource, field_id)
            .min(limit - balance);
        if amount == 0 {
            doc.inventory = Some(ledger);
            return Ok::<_, u32>(());
        }
        let spent = base
            .spend(
                &ledger,
                &[Cost {
                    kind: DropKind::Resource,
                    id: field_id,
                    count: amount,
                }],
            )
            .map_err(|_| DATABASE_ERROR)?;
        let updated = base
            .grant(
                &spent,
                &[Drop {
                    kind: DropKind::Resource,
                    id: resource_id,
                    count: amount,
                }],
            )
            .map_err(|_| DATABASE_ERROR)?;
        doc.inventory = Some(updated);
        Ok::<_, u32>(())
    });
    match result {
        Some(Ok(())) => {
            let doc = state.read(Some(commander.0), Clone::clone)?;
            let ledger = doc.inventory.as_ref()?;
            let inventory = Inventory::from_login(&player_frame.payload, &items_frame.payload)?;
            let effective = inventory.effective(ledger);
            let projected =
                crate::inventory::ledger::project_resources(&player_frame.payload, &effective)?;
            let player = Sc11003::decode(projected.as_slice()).ok()?;
            let resources = player
                .resource_list
                .into_iter()
                .map(|resource| Resource {
                    r#type: resource.r#type,
                    num: resource.num,
                })
                .collect();
            Some(Reply::from(Sc11014 { result: 0 }).with_push(
                11004,
                &Sc11004 {
                    resource_list: resources,
                },
            ))
        }
        Some(Err(crate::player::store::StoreError::Rejected(code))) => {
            Some(Sc11014 { result: code }.into())
        }
        Some(Err(crate::player::store::StoreError::Persist(_))) => Some(
            Sc11014 {
                result: DATABASE_ERROR,
            }
            .into(),
        ),
        None => Some(
            Sc11014 {
                result: DATABASE_ERROR,
            }
            .into(),
        ),
    }
}
