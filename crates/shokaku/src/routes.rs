use crate::{
    login::roster::Roster,
    packet::Packet,
    player::store::StoreError,
    proto::*,
    router::{Commander, Ctx, Router},
};
use prost::Message;
use std::collections::{BTreeMap, BTreeSet};

macro_rules! packet {
    ($name:ident, $request:ty, $response:ty, $id:expr) => {
        pub struct $name;
        impl Packet for $name {
            const REQUEST: u16 = $id;
            const RESPONSE: u16 = $id + 1;
            type Request = $request;
            type Response = $response;
        }
    };
}
packet!(Skin, Cs12202, Sc12203, 12202);
packet!(Enable, Cs12204, Sc12205, 12204);
packet!(Mode, Cs12206, Sc12207, 12206);
pub struct Ships;
impl Packet for Ships {
    const REQUEST: u16 = 12208;
    const RESPONSE: u16 = 12209;
    type Request = Cs12208;
    type Response = Sc12209;
    fn valid_payload(payload: &[u8]) -> bool {
        use crate::packet::Required;
        let Some(wire) = crate::wire::WireMessage::parse(payload) else {
            return false;
        };
        wire.repeated(1).all(|value| {
            value
                .as_bytes()
                .is_some_and(|bytes| crate::wire::has_fields(bytes, Kvdata2::REQUIRED))
        })
    }
}
packet!(Like, Cs17107, Sc17108, 17107);
packet!(Total, Cs11800, Sc11801, 11800);
packet!(Batch, Cs12212, Sc12213, 12212);
packet!(Rename, Cs11007, Sc11008, 11007);

pub fn router() -> Router {
    Router::new()
        .authed::<crate::ship_lock::ShipLock, _>(crate::ship_lock::route)
        .authed::<crate::ship_rename::ShipRename, _>(crate::ship_rename::route)
        .authed::<crate::ship_preference::ShipPreference, _>(crate::ship_preference::route)
        .authed::<Skin, _>(skin)
        .authed::<Enable, _>(enable)
        .authed::<Mode, _>(mode)
        .authed::<Ships, _>(ships)
        .authed::<Like, _>(like)
        .authed::<Total, _>(total)
        .authed::<Batch, _>(batch)
        .authed::<Rename, _>(rename)
}

fn skin(ctx: &Ctx<'_>, commander: Commander, req: Cs12202) -> Option<Sc12203> {
    use crate::ship_skin::{ShipFacts, SkinError, validate};
    let snapshot = ctx.snapshot?;
    let state = ctx.player_state?;
    let skins = Sc12201::decode(snapshot.payload(12201)?).ok()?;
    let result = state.write(Some(commander.0), |doc| {
        let roster = Roster::new(snapshot, doc);
        let ship = roster.ship(req.ship_id);
        let mut owned: BTreeSet<u32> = skins
            .skin_list
            .iter()
            .filter(|s| s.time == 0 || s.time > ctx.clock.unix_seconds())
            .map(|s| s.id)
            .collect();
        owned.extend(doc.ship_skins.values().map(|s| s.skin_id));
        let shadows = ship
            .as_ref()
            .map(|s| s.owned_phantoms.clone())
            .unwrap_or_default();
        let group = ship
            .as_ref()
            .and_then(|s| ctx.gamedata?.ship_group(s.template_id));
        let facts = ShipFacts {
            owned: ship.is_some() && roster.owned_ids().contains(&req.ship_id),
            ship_group: group.unwrap_or(0),
            owned_skin_ids: &owned,
            valid_shadow_ids: &shadows,
        };
        validate(req.ship_id, req.skin_id, req.skin_shadow, &facts, |id| {
            group.and_then(|_| ctx.gamedata?.skin(id).map(|s| s.ship_group))
        })?;
        doc.ship_skins.insert(
            req.ship_id,
            crate::player::document::ShipSkin {
                skin_id: req.skin_id,
                skin_shadow: req.skin_shadow,
            },
        );
        Ok::<_, SkinError>(())
    })?;
    Some(Sc12203 {
        result: match result {
            Ok(()) => 0,
            Err(StoreError::Rejected(e)) => e.into(),
            Err(StoreError::Persist(_)) => SkinError::Persistence.into(),
        },
    })
}

fn random_update(
    ctx: &Ctx<'_>,
    commander: Commander,
    change: impl FnOnce(
        &mut crate::random_flagship::RandomFlagship,
    ) -> Result<(), crate::random_flagship::RandomFlagshipError>,
) -> Option<u32> {
    use crate::random_flagship::{RandomFlagshipError, RandomFlagshipFacts, validate};
    let snapshot = ctx.snapshot?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let roster = Roster::new(snapshot, doc);
        let owned_ships = roster.owned_ids().clone();
        let owned_phantoms = owned_ships
            .iter()
            .flat_map(|id| {
                roster.ship(*id).into_iter().flat_map(move |ship| {
                    ship.owned_phantoms
                        .into_iter()
                        .map(move |shadow| (*id, shadow))
                })
            })
            .collect();
        let facts = RandomFlagshipFacts {
            owned_ships,
            owned_phantoms,
        };
        let mut next = doc.random_flagship.clone().unwrap_or_default();
        change(&mut next)?;
        validate(&next, &facts)?;
        doc.random_flagship = Some(next);
        Ok::<_, RandomFlagshipError>(())
    })?;
    Some(match result {
        Ok(()) => 0,
        Err(StoreError::Rejected(e)) => e.into(),
        Err(StoreError::Persist(_)) => RandomFlagshipError::PersistenceFailed.into(),
    })
}
fn enable(ctx: &Ctx<'_>, c: Commander, req: Cs12204) -> Option<Sc12205> {
    Some(Sc12205 {
        result: random_update(ctx, c, |v| {
            v.enabled = match req.flag {
                0 => false,
                1 => true,
                _ => return Err(crate::random_flagship::RandomFlagshipError::InvalidValue),
            };
            Ok(())
        })?,
    })
}
fn mode(ctx: &Ctx<'_>, c: Commander, req: Cs12206) -> Option<Sc12207> {
    Some(Sc12207 {
        result: random_update(ctx, c, |v| {
            v.mode = req.flag;
            Ok(())
        })?,
    })
}
fn ships(ctx: &Ctx<'_>, c: Commander, req: Cs12208) -> Option<Sc12209> {
    use crate::random_flagship::{RandomFlagshipError, RandomFlagshipShip};
    Some(Sc12209 {
        result: random_update(ctx, c, |v| {
            if req.ship_shadow_list.is_empty() || req.ship_shadow_list.len() > 300 {
                return Err(RandomFlagshipError::InvalidValue);
            }
            for item in req.ship_shadow_list {
                if item.value2 > 1 {
                    return Err(RandomFlagshipError::InvalidValue);
                }
                let ship = RandomFlagshipShip {
                    ship_id: item.key,
                    shadow: item.value1,
                };
                if item.value2 == 1 {
                    if !v.ships.contains(&ship) {
                        v.ships.push(ship);
                    }
                } else {
                    v.ships.retain(|s| *s != ship);
                }
            }
            Ok(())
        })?,
    })
}
fn like(ctx: &Ctx<'_>, c: Commander, req: Cs17107) -> Option<Sc17108> {
    use crate::ship_like::LikeError;
    let result = ctx.player_state?.write(Some(c.0), |doc| {
        if req.ship_group_id == 0 {
            return Err(LikeError::InvalidGroup);
        }
        doc.ship_likes.insert(req.ship_group_id);
        Ok(())
    })?;
    Some(Sc17108 {
        result: match result {
            Ok(()) => 0,
            Err(StoreError::Rejected(e)) => e.into(),
            Err(StoreError::Persist(_)) => LikeError::PersistenceFailed.into(),
        },
    })
}
fn total(ctx: &Ctx<'_>, c: Commander, req: Cs11800) -> Option<Sc11801> {
    if req.r#type != 0 {
        return None;
    }
    let count = ctx.player_state?.read(Some(c.0), |doc| {
        Roster::new(ctx.snapshot?, doc)
            .owned_ids()
            .len()
            .try_into()
            .ok()
    })??;
    Some(Sc11801 { ship_count: count })
}
fn batch(ctx: &Ctx<'_>, c: Commander, req: Cs12212) -> Option<Sc12213> {
    let snapshot = ctx.snapshot?;
    let counts = ctx.player_state?.read(Some(c.0), |doc| {
        let roster = Roster::new(snapshot, doc);
        let mut counts = BTreeMap::<u32, u32>::new();
        for id in roster.owned_ids() {
            if let Some(ship) = roster.ship(*id) {
                *counts.entry(ship.template_id).or_default() += 1;
            }
        }
        counts
    })?;
    Some(Sc12213 {
        ship_count_list: req
            .ship_id_list
            .into_iter()
            .map(|id| Kvdata {
                key: id,
                value: counts.get(&id).copied().unwrap_or(0),
            })
            .collect(),
    })
}
fn rename(ctx: &Ctx<'_>, c: Commander, req: Cs11007) -> Option<Sc11008> {
    use crate::player_rename::{RenameError, RenameFacts, evaluate};
    let snapshot = ctx.snapshot?;
    let profile = snapshot.authenticated_profile(c.0)?;
    let login = Sc11003::decode(snapshot.payload(11003)?).ok()?;
    let inventory = crate::inventory::Inventory::from_login(
        snapshot.payload(11003)?,
        snapshot.payload(15001)?,
    )?;
    let result = ctx.player_state?.write(Some(c.0), |doc| {
        let commander = doc.commander.clone().unwrap_or_default();
        let ledger = doc.inventory.clone().unwrap_or_default();
        let facts = RenameFacts {
            current_name: commander.name.as_deref().unwrap_or(&login.name),
            last_renamed_at: commander.renamed_at,
            level: profile.level,
            inventory: &inventory,
            ledger: &ledger,
        };
        let plan = evaluate(&facts, req.r#type, &req.name, ctx.clock.unix_seconds())?;
        doc.commander = Some(crate::player::document::Commander {
            name: Some(plan.new_name),
            renamed_at: plan.renamed_at,
        });
        doc.inventory = Some(plan.new_ledger);
        Ok::<_, RenameError>(())
    })?;
    Some(Sc11008 {
        result: match result {
            Ok(()) => 0,
            Err(StoreError::Rejected(e)) => e.into(),
            Err(StoreError::Persist(_)) => RenameError::PersistFailed.into(),
        },
    })
}
