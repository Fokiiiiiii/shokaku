use crate::{
    inventory::ledger::{Cost, DropKind, Inventory},
    login::roster::Roster,
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{Cs12210, Sc12211, Sc63100, Shipinfo},
};
use prost::Message;

const UNLOCK_LEVEL: u32 = 100;
const LEVEL_TARGET: u32 = 120;
const BLUEPRINT_TARGET: u32 = 30;
const GEM_COST: u64 = 200;
pub const VICTORY_TARGET: u32 = 200;

fn developed_level(
    research: &crate::fleet::technology_start::TechnologyResearchState,
    id: u32,
) -> u32 {
    if research.active_ship_id == Some(id)
        || research
            .blueprint_ship
            .as_ref()
            .is_some_and(|bytes| Shipinfo::decode(bytes.as_slice()).is_ok_and(|ship| ship.id == id))
    {
        research.blueprint_level
    } else {
        0
    }
}

pub fn record_victories(
    doc: &mut crate::player::document::PlayerDocument,
    ids: impl IntoIterator<Item = u32>,
) {
    for id in ids.into_iter().collect::<std::collections::BTreeSet<_>>() {
        if id != 0
            && (doc.phantom_victories.contains_key(&id) || doc.phantom_victories.len() < 65536)
        {
            let count = doc.phantom_victories.entry(id).or_default();
            *count = (*count + 1).min(VICTORY_TARGET);
        }
    }
}

pub struct Finish;
impl Packet for Finish {
    const REQUEST: u16 = 12210;
    const RESPONSE: u16 = 12211;
    type Request = Cs12210;
    type Response = Sc12211;
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, request: Cs12210) -> Option<Sc12211> {
    let result = (|| {
        let snapshot = ctx.snapshot?;
        let state = ctx.player_state?;
        let inventory = Inventory::starting(snapshot)?;
        let blueprint = snapshot
            .payload(63100)
            .and_then(|v| Sc63100::decode(v).ok());
        state.write(Some(commander.0), |doc| {
            let roster = Roster::new(snapshot, ctx.grant, doc);
            let view = roster.ship(request.ship_id).ok_or(())?;
            let bytes = roster.ship_bytes(request.ship_id).ok_or(())?;
            let ship = Shipinfo::decode(bytes.as_slice()).map_err(|_| ())?;
            let level = doc
                .academy
                .as_ref()
                .and_then(|academy| academy.ship_updates.get(&ship.id))
                .and_then(|bytes| Shipinfo::decode(bytes.as_slice()).ok())
                .map_or(ship.level, |progress| progress.level);
            let research = ctx
                .gamedata
                .and_then(|data| {
                    data.ship_template(ship.template_id)
                        .map(|row| data.is_blueprint(row.group_type))
                })
                .unwrap_or(false);
            if !research
                || level < UNLOCK_LEVEL
                || view.owned_phantoms.contains(&request.skin_shadow_id)
            {
                return Err(());
            }
            match request.skin_shadow_id {
                1 if level >= LEVEL_TARGET => (),
                2 if ship
                    .strength_list
                    .first()
                    .is_some_and(|strength| strength.id >= BLUEPRINT_TARGET)
                    || doc.technology_research.as_ref().is_some_and(|research| {
                        developed_level(research, ship.id) >= BLUEPRINT_TARGET
                    })
                    || blueprint.as_ref().is_some_and(|list| {
                        list.blueprint_list.iter().any(|item| {
                            item.ship_id == ship.id && item.blue_print_level >= BLUEPRINT_TARGET
                        })
                    }) => {}
                3 if doc.phantom_victories.get(&ship.id).copied().unwrap_or(0)
                    >= VICTORY_TARGET => {}
                4 if view.proposed => (),
                5 | 6 => {
                    let ledger = inventory
                        .spend(
                            &doc.inventory.clone().unwrap_or_default(),
                            &[Cost {
                                kind: DropKind::Resource,
                                id: 4,
                                count: GEM_COST,
                            }],
                        )
                        .map_err(|_| ())?;
                    doc.inventory = Some(ledger);
                }
                _ => return Err(()),
            }
            doc.ship_shadows
                .entry(ship.id)
                .or_default()
                .insert(request.skin_shadow_id);
            doc.store_shadow_skins(ship.id).ok_or(())?;
            Ok::<_, ()>(())
        })
    })();
    Some(Sc12211 {
        result: u32::from(!matches!(result, Some(Ok(())))),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phantom_development_uses_the_matching_saved_ship() {
        let research = crate::fleet::technology_start::TechnologyResearchState {
            blueprint_ship: Some(
                Shipinfo {
                    id: 42,
                    ..Default::default()
                }
                .encode_to_vec(),
            ),
            blueprint_level: 30,
            ..Default::default()
        };
        assert_eq!(developed_level(&research, 42), 30);
        assert_eq!(developed_level(&research, 43), 0);
    }
}
