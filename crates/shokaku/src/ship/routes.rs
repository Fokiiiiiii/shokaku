use crate::login::roster::Roster;
use crate::network::router::{Commander, Ctx, Reply, Router};
use crate::network::routes::packet;
use crate::player::store::StoreError;
use crate::{packet::Packet, proto::*};
use prost::Message;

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
packet!(ReportShipDiscussion, Cs17109, Sc17110, 17109);
packet!(ClaimTrophy, Cs17301, Sc17302, 17301);
packet!(Total, Cs11800, Sc11801, 11800);
packet!(Batch, Cs12212, Sc12213, 12212);
packet!(RegularBuildExchange, Cs12047, Sc12048, 12047);
packet!(ShipEquip, Cs12006, Sc12007, 12006);
packet!(ShipBuildQuickFinish, Cs12008, Sc12009, 12008);
pub struct ClientReport;
impl Packet for ClientReport {
    const REQUEST: u16 = 12299;
    const RESPONSE: u16 = 0;
    type Request = Cs12299;
    type Response = Sc12048;
}

pub(crate) fn register(router: Router) -> Router {
    router
        .authed::<RegularBuildExchange, _>(crate::ship::build_exchange::route)
        .authed::<ShipEquip, _>(crate::ship::equipment_build_quick::route_equip)
        .authed::<ShipBuildQuickFinish, _>(crate::ship::equipment_build_quick::route_quick_finish)
        .authed_silent::<ClientReport, _>(crate::ship::build_exchange::client_report)
        .authed_silent::<crate::ship::ur_exchange_tracking::Track, _>(
            crate::ship::ur_exchange_tracking::route,
        )
        .authed::<crate::ship::oath::Oath, _>(crate::ship::oath::route)
        .authed_with_pushes::<crate::ship::advancement::CollectBuild, _>(
            crate::ship::advancement::collect_builds_with_collection,
        )
        .authed::<crate::ship::build::BuildResults, _>(crate::ship::build::route_results)
        .authed::<crate::ship::build::BuildConfirm, _>(crate::ship::build::route_confirm)
        .authed::<crate::ship::dockyard::UpgradeStar, _>(crate::ship::dockyard::upgrade_star)
        .authed::<crate::ship::dockyard::ShipQuery, _>(crate::ship::dockyard::ship_query)
        .authed::<crate::ship::dockyard::EquipSkin, _>(crate::ship::dockyard::equip_skin)
        .authed::<crate::ship::dockyard::UpgradeMaxLevel, _>(
            crate::ship::dockyard::upgrade_max_level,
        )
        .authed::<ReportShipDiscussion, _>(
            crate::ship::discussion_reports_and_trophies::report_ship_discussion,
        )
        .authed::<ClaimTrophy, _>(crate::ship::discussion_reports_and_trophies::claim_trophy)
        .authed::<crate::ship::social::DisplayMedals, _>(crate::ship::social::display_medals)
        .authed::<crate::ship::social::RequestEquipCodes, _>(
            crate::ship::social::request_equip_codes,
        )
        .authed::<crate::ship::social::ShareEquipCode, _>(crate::ship::social::share_equip_code)
        .authed::<crate::ship::social::LikeEquipCode, _>(crate::ship::social::like_equip_code)
        .authed::<crate::ship::development::Remould, _>(crate::ship::development::remould)
        .authed::<crate::ship::development::ModShip, _>(crate::ship::development::mod_ship)
        .authed::<crate::ship::development::ShipMaintenance, _>(
            crate::ship::development::ship_maintenance,
        )
        .authed::<crate::ship::social::ReportEquipCode, _>(crate::ship::social::report_equip_code)
        .authed::<crate::ship::phantom::Finish, _>(crate::ship::phantom::route)
        .authed::<crate::ship::equipment_upgrade::Upgrade, _>(crate::ship::equipment_upgrade::route)
        .authed::<crate::ship::equipment_transform::Transform, _>(
            crate::ship::equipment_transform::route,
        )
        .authed::<crate::ship::meta_repair::Repair, _>(crate::ship::meta_repair::repair)
        .authed::<crate::ship::meta_repair::RepairLegacy, _>(
            crate::ship::meta_repair::repair_legacy,
        )
        .authed::<crate::ship::meta_character::Energy, _>(crate::ship::meta_character::energy)
        .authed::<crate::ship::meta_character::EnergyLegacy, _>(
            crate::ship::meta_character::energy_legacy,
        )
        .authed::<crate::ship::meta_character::ShipInfo, _>(crate::ship::meta_character::ship_info)
        .authed::<crate::ship::meta_character::Switch, _>(crate::ship::meta_character::switch)
        .authed::<crate::ship::meta_character::LevelUp, _>(crate::ship::meta_character::level_up)
        .authed::<crate::ship::meta_character::Unlock, _>(crate::ship::meta_character::unlock)
        .authed::<crate::ship::meta_character_unlock::UnlockShipLegacy, _>(
            crate::ship::meta_character_unlock::unlock,
        )
        .authed::<crate::ship::meta_character::TacticsInfo, _>(
            crate::ship::meta_character::tactics_info,
        )
        .authed::<crate::ship::meta_character::TacticsDetails, _>(
            crate::ship::meta_character::tactics_details,
        )
        .authed::<crate::ship::meta_character::QuickTactics, _>(
            crate::ship::meta_character::quick_tactics,
        )
        .authed::<crate::ship::lock::ShipLock, _>(crate::ship::lock::route)
        .authed::<crate::ship::rename::ShipRename, _>(crate::ship::rename::route)
        .authed::<crate::ship::preference::ShipPreference, _>(crate::ship::preference::route)
        .authed::<Skin, _>(skin)
        .authed::<Enable, _>(enable)
        .authed::<Mode, _>(mode)
        .authed::<Ships, _>(ships)
        .authed_with_pushes::<Like, _>(like)
        .authed::<crate::ship::collection::alternative::Review, _>(
            crate::ship::collection::review_discussion,
        )
        .authed::<crate::ship::collection::UnlockCryptolalia, _>(
            crate::ship::collection::unlock_cryptolalia,
        )
        .authed_with_pushes::<crate::ship::collection::CollectionAward, _>(
            crate::ship::collection::collection_award,
        )
        .authed::<crate::ship::collection::FetchDiscussion, _>(
            crate::ship::collection::fetch_discussion,
        )
        .authed::<crate::ship::collection::PostDiscussion, _>(
            crate::ship::collection::post_discussion,
        )
        .authed::<Total, _>(total)
        .authed::<Batch, _>(batch)
        .authed_with_pushes::<crate::ship::build_retire::Build, _>(
            crate::ship::build_retire::build_with_weekly,
        )
        .authed_with_pushes::<crate::ship::build_retire::Retire, _>(
            crate::ship::build_retire::retire_with_weekly,
        )
}

fn skin(ctx: &Ctx<'_>, commander: Commander, req: Cs12202) -> Option<Sc12203> {
    use crate::ship::skin::{ShipFacts, SkinError, validate};
    let snapshot = ctx.snapshot?;
    let state = ctx.player_state?;
    let result = state.write(Some(commander.0), |doc| {
        let roster = Roster::new(snapshot, ctx.grant, doc);
        let ship = roster.ship(req.ship_id);
        let mut owned = roster
            .owned_skin_ids(ctx.clock.unix_seconds())
            .ok_or(SkinError::Persistence)?;
        if let Some(skin) = ctx.gamedata.and_then(|data| data.skin(req.skin_id))
            && (skin.skin_type == Some(3)
                || (skin.skin_type == Some(1) && ship.as_ref().is_some_and(|s| s.proposed)))
        {
            owned.insert(req.skin_id);
        }
        let shadows = ship
            .as_ref()
            .map(|s| s.owned_phantoms.clone())
            .unwrap_or_default();
        let group = ship.as_ref().and_then(|s| {
            ctx.gamedata?
                .ship_template(s.template_id)
                .map(|template| template.group_type)
        });
        let default_skin = ship
            .as_ref()
            .and_then(|s| ctx.gamedata?.ship_statistics(s.template_id)?.skin_id);
        let skin_id = if req.skin_id != 0 && default_skin == Some(req.skin_id) {
            0
        } else {
            req.skin_id
        };
        if let (Some(data), Some(group), Some(skin)) = (
            ctx.gamedata,
            group,
            ctx.gamedata.and_then(|data| data.skin(skin_id)),
        ) && skin.ship_group == group
            && skin.skin_type == Some(2)
            && roster
                .ship_bytes(req.ship_id)
                .and_then(|bytes| Shipinfo::decode(bytes.as_slice()).ok())
                .is_some_and(|ship| crate::ship::skin::remoulded(data, group, &ship))
        {
            owned.insert(skin_id);
        }
        let facts = ShipFacts {
            owned: ship.is_some() && roster.owned_ids().contains(&req.ship_id),
            ship_group: group.unwrap_or(0),
            owned_skin_ids: &owned,
            valid_shadow_ids: &shadows,
        };
        validate(req.ship_id, skin_id, req.skin_shadow, &facts, |id| {
            let data = ctx.gamedata?;
            let skin = data.skin(id)?;
            let group = group?;
            if skin.ship_group == group {
                return Some(group);
            }
            let shared = data
                .ship_group(group)?
                .share_group_id
                .clone()
                .and_then(|value| crate::player::gamedata::value_entries_from(value).ok())
                .unwrap_or_default()
                .iter()
                .filter_map(|value| value.as_u64().and_then(|id| u32::try_from(id).ok()))
                .collect::<Vec<_>>();
            let view = ship.as_ref()?;
            crate::ship::skin::shared_skin_allowed(
                &shared,
                skin.ship_group,
                skin.skin_type.unwrap_or_default(),
                view.intimacy,
                view.proposed,
            )
            .then_some(group)
        })?;
        if req.skin_shadow == 0 {
            if let Some(previous) = doc.ship_skins.get(&req.ship_id)
                && previous.skin_shadow != 0
            {
                doc.ship_shadow_skins
                    .entry(req.ship_id)
                    .or_default()
                    .entry(previous.skin_shadow)
                    .or_insert(previous.skin_id);
            }
            doc.ship_skins.insert(
                req.ship_id,
                crate::player::document::ShipSkin {
                    skin_id,
                    skin_shadow: 0,
                },
            );
            doc.store_ship_skin(req.ship_id)
                .ok_or(SkinError::Persistence)?;
        } else {
            doc.ship_shadow_skins
                .entry(req.ship_id)
                .or_default()
                .insert(req.skin_shadow, skin_id);
        }
        doc.store_shadow_skins(req.ship_id)
            .ok_or(SkinError::Persistence)?;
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
        &mut crate::ship::random_flagship::RandomFlagship,
        &crate::ship::random_flagship::RandomFlagshipFacts,
    ) -> Result<(), crate::ship::random_flagship::RandomFlagshipError>,
) -> Option<u32> {
    use crate::ship::random_flagship::{RandomFlagshipError, RandomFlagshipFacts, validate};
    let snapshot = ctx.snapshot?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let roster = Roster::new(snapshot, ctx.grant, doc);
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
        change(&mut next, &facts)?;
        validate(&next, &facts)?;
        doc.random_flagship = Some(next);
        doc.strip_ship_selections();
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
        result: random_update(ctx, c, |v, _| {
            v.enabled = match req.flag {
                0 => false,
                1 => true,
                _ => return Err(crate::ship::random_flagship::RandomFlagshipError::InvalidValue),
            };
            Ok(())
        })?,
    })
}
fn mode(ctx: &Ctx<'_>, c: Commander, req: Cs12206) -> Option<Sc12207> {
    Some(Sc12207 {
        result: random_update(ctx, c, |v, _| {
            v.mode = req.flag;
            Ok(())
        })?,
    })
}
fn ships(ctx: &Ctx<'_>, c: Commander, req: Cs12208) -> Option<Sc12209> {
    use crate::ship::random_flagship::{RandomFlagshipError, RandomFlagshipShip};
    Some(Sc12209 {
        result: random_update(ctx, c, |v, facts| {
            if req.ship_shadow_list.is_empty() || req.ship_shadow_list.len() > 300 {
                return Err(RandomFlagshipError::InvalidValue);
            }
            if req.ship_shadow_list.iter().any(|item| item.value2 == 0) {
                v.ships.retain(|item| {
                    facts.owned_ships.contains(&item.ship_id)
                        && facts.owned_phantoms.contains(&(item.ship_id, item.shadow))
                });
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
fn like(ctx: &Ctx<'_>, c: Commander, req: Cs17107) -> Option<Reply<Sc17108>> {
    use crate::ship::like::LikeError;
    let collection = ctx
        .snapshot
        .and_then(|s| Sc17001::decode(s.payload(17001)?).ok());
    let groups = collection.as_ref().map(|c| &c.ship_info_list);
    let owned_groups: Vec<u32> = ctx
        .snapshot
        .map(|snapshot| {
            let doc = Default::default();
            let roster = Roster::new(snapshot, ctx.grant, &doc);
            roster
                .owned_ids()
                .iter()
                .filter_map(|id| {
                    let ship = roster.ship(*id)?;
                    Some(ctx.gamedata?.ship_template(ship.template_id)?.group_type)
                })
                .collect()
        })
        .unwrap_or_default();
    let known = groups.is_some_and(|g| !g.is_empty()) || !owned_groups.is_empty();
    let original = groups
        .and_then(|g| g.iter().find(|g| g.id == req.ship_group_id))
        .cloned();
    let result = ctx.player_state?.write(Some(c.0), |doc| {
        if req.ship_group_id == 0
            || (known && original.is_none() && !owned_groups.contains(&req.ship_group_id))
        {
            return Err(LikeError::InvalidGroup);
        }
        doc.like_group(
            req.ship_group_id,
            original.as_ref().is_none_or(|g| g.heart_flag == 0),
        )
        .ok_or(LikeError::PersistenceFailed)
    })?;
    match result {
        Ok(increment) => {
            let mut info = original.unwrap_or(ShipStatisticsInfo {
                id: req.ship_group_id,
                ..Default::default()
            });
            info.heart_flag = 1;
            if increment {
                info.heart_count = info.heart_count.saturating_add(1);
            }
            Some(Reply::from(Sc17108 { result: 0 }).with_push(17004, &Sc17004 { ship_info: info }))
        }
        Err(error) => Some(Reply::from(Sc17108 {
            result: match error {
                StoreError::Rejected(e) => e.into(),
                StoreError::Persist(_) => LikeError::PersistenceFailed.into(),
            },
        })),
    }
}

fn total(ctx: &Ctx<'_>, c: Commander, req: Cs11800) -> Option<Sc11801> {
    if req.r#type != 0 {
        return None;
    }
    let snapshot = ctx.snapshot?;
    snapshot.authenticated_profile(c.0)?;
    let count = |doc: &crate::player::document::PlayerDocument| {
        Roster::new(snapshot, ctx.grant, doc).owned_ids().len()
    };
    let count = match ctx.player_state {
        Some(state) => state.read(Some(c.0), count)?,
        None => count(&Default::default()),
    };
    let count = count.try_into().ok()?;
    Some(Sc11801 { ship_count: count })
}
fn batch(ctx: &Ctx<'_>, c: Commander, req: Cs12212) -> Option<Sc12213> {
    let snapshot = ctx.snapshot?;
    let ids = ctx.player_state?.read(Some(c.0), |doc| {
        let roster = Roster::new(snapshot, ctx.grant, doc);
        let known = crate::ship::count::known_research_ships(
            snapshot.payload(63100),
            doc.technology_research.as_ref(),
        );
        let mut progress = crate::ship::count::phantom_progress(req.ship_id_list, |id| {
            roster.ship(id).is_some_and(|ship| {
                ctx.gamedata.map_or_else(
                    || known.contains(&id),
                    |data| {
                        data.ship_template(ship.template_id)
                            .is_some_and(|template| data.is_blueprint(template.group_type))
                    },
                )
            })
        });
        for item in &mut progress {
            item.value = doc.phantom_victories.get(&item.key).copied().unwrap_or(0);
        }
        progress
    })?;
    Some(Sc12213 {
        ship_count_list: ids,
    })
}
