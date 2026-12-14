use crate::{
    inventory::ledger::{Cost, DropKind, Inventory},
    network::router::{Commander, Ctx},
    packet::{Packet, Required},
    player::{document::PlayerDocument, gamedata::GameData, store::StoreError},
};
use prost::Message;
use serde_json::Value;
use shokaku_core::proto;
use std::collections::BTreeSet;

use super::{
    encounters::initialize_encounters,
    fleet_supply::fleet_ammo,
    session::{FleetDuty, num, store_chapter},
    sortie_map::build_chapter,
};

#[derive(Clone, PartialEq, Message)]
pub struct FleetRequest {
    #[prost(uint32, required, tag = "1")]
    pub(super) id: u32,
    #[prost(bytes, optional, tag = "2")]
    pub(super) fleet: Option<Vec<u8>>,
    #[prost(uint32, optional, tag = "3")]
    pub(super) operation_item: Option<u32>,
    #[prost(uint32, optional, tag = "4")]
    pub(super) loop_flag: Option<u32>,
    #[prost(message, repeated, tag = "5")]
    pub(super) fleet_duties: Vec<FleetDuty>,
}
impl Required for FleetRequest {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, Message)]
pub struct FleetResponse {
    #[prost(uint32, required, tag = "1")]
    pub(super) result: u32,
    #[prost(bytes, optional, tag = "2")]
    pub(super) current_chapter: Option<Vec<u8>>,
}

#[derive(Clone, PartialEq, Message)]
pub struct CustomFleetRequest {
    #[prost(uint32, required, tag = "1")]
    id: u32,
    #[prost(bytes, required, tag = "2")]
    fleet: Vec<u8>,
}
impl Required for CustomFleetRequest {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, Message)]
pub struct CustomFleetResponse {
    #[prost(uint32, required, tag = "1")]
    result: u32,
}

pub struct Tracking;
impl Packet for Tracking {
    const REQUEST: u16 = 13101;
    const RESPONSE: u16 = 13102;
    type Request = FleetRequest;
    type Response = FleetResponse;
    fn failure_response() -> Option<Self::Response> {
        Some(FleetResponse {
            result: 1,
            current_chapter: None,
        })
    }
}

pub struct UpdateCustomFleet;
impl Packet for UpdateCustomFleet {
    const REQUEST: u16 = 13107;
    const RESPONSE: u16 = 13108;
    type Request = CustomFleetRequest;
    type Response = CustomFleetResponse;
    fn failure_response() -> Option<Self::Response> {
        Some(CustomFleetResponse { result: 1 })
    }
}

pub(super) fn valid_fleet(fleet: &proto::FleetInfo, owned: &BTreeSet<u32>) -> bool {
    let mut ids = BTreeSet::new();
    fleet
        .main_team
        .iter()
        .chain(&fleet.submarine_team)
        .chain(&fleet.support_team)
        .flat_map(|team| team.ship_list.iter())
        .all(|id| *id > 0 && owned.contains(id) && ids.insert(*id))
}

fn owned(ctx: &Ctx<'_>, doc: &PlayerDocument) -> Option<BTreeSet<u32>> {
    Some(
        crate::login::roster::Roster::new(ctx.snapshot?, ctx.grant, doc)
            .owned_ids()
            .clone(),
    )
}

pub(super) fn operation_cost_percent(data: &GameData, buffs: &[u32]) -> u64 {
    let total = buffs
        .iter()
        .filter_map(|&id| {
            let row = data.world_config("benefit_buff_template", id)?;
            (row.get("benefit_type")?.as_str()? == "more_oil").then_some(())?;
            let value = row.get("benefit_effect")?;
            value.as_i64().or_else(|| value.as_str()?.parse().ok())
        })
        .sum::<i64>();
    (100 + total).max(100) as u64
}

fn sortie_buffs(data: &GameData, item: u32) -> Option<Vec<u32>> {
    if item == 0 {
        return Some(Vec::new());
    }
    let item = data.item(item)?;
    if item.usage.as_deref() != Some("usage_special_operation") {
        return None;
    }
    let args = item.usage_arg.as_ref()?;
    let parsed;
    let args = if let Some(args) = args.as_str() {
        parsed = serde_json::from_str::<Value>(args).ok()?;
        &parsed
    } else {
        args
    };
    let buffs: Vec<_> = args
        .as_array()?
        .iter()
        .map(|value| u32::try_from(value.as_u64()?).ok())
        .collect::<Option<_>>()?;
    (!buffs.is_empty()
        && buffs
            .iter()
            .all(|&id| data.world_config("benefit_buff_template", id).is_some()))
    .then_some(buffs)
}

pub fn tracking(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: FleetRequest,
) -> Option<FleetResponse> {
    let Some(template) = ctx
        .gamedata
        .and_then(|config| config.chapter_templates.get(&request.id))
    else {
        return Some(FleetResponse {
            result: 1,
            current_chapter: None,
        });
    };
    let campaign = ctx
        .snapshot
        .and_then(|snapshot| proto::Sc13001::decode(snapshot.payload(13001)?).ok())
        .unwrap_or_default();
    let unlocked = chapter_unlocked(ctx, commander, request.id, template, &campaign);
    let event_open = ctx.player_state?.read(Some(commander.0), |doc| {
        crate::gm::event::chapter_is_open(doc, request.id, ctx.clock.unix_seconds())
    })?;
    if !unlocked || !event_open {
        return Some(FleetResponse {
            result: 1,
            current_chapter: None,
        });
    }
    let Some(fleet) = request
        .fleet
        .as_deref()
        .and_then(|bytes| proto::FleetInfo::decode(bytes).ok())
    else {
        return Some(FleetResponse {
            result: 1,
            current_chapter: None,
        });
    };
    let data = ctx.gamedata?;
    let item = request.operation_item.unwrap_or(0);
    let support_oil = submarine_support_oil(data, template, &fleet);
    let inventory = Inventory::starting(ctx.snapshot?)?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        if doc.chapter_session.is_some() || !valid_fleet(&fleet, &owned(ctx, doc).ok_or(())?) {
            return Err(());
        }
        let mut chapter =
            build_chapter(request.id, template, fleet, ctx.clock.unix_seconds()).ok_or(())?;
        chapter.operation_buff = sortie_buffs(data, item).ok_or(())?;
        let oil = u64::from(num(template, "oil", 0) + support_oil)
            * operation_cost_percent(data, &chapter.operation_buff)
            / 100;
        doc.chapter_battle_update.clear();
        let costs = sortie_costs(oil, item);
        let ledger = doc.inventory.clone().unwrap_or_default();
        doc.inventory = Some(inventory.spend(&ledger, &costs).map_err(|_| ())?);
        crate::chapter::remaster_tickets::spend(
            doc,
            &campaign,
            data,
            ctx.clock.unix_seconds(),
            crate::chapter::remaster_tickets::campaign_cost(data, request.id),
        )?;
        if let Some(flag) = request.loop_flag {
            chapter.loop_flag = Some(flag);
        }
        initialize_encounters(&mut chapter, template, data);
        let roster = crate::login::roster::Roster::new(ctx.snapshot.ok_or(())?, ctx.grant, doc);
        for group in &mut chapter.main_group_list {
            group.bullet = fleet_ammo(group, template, data, &roster, false);
        }
        for group in &mut chapter.submarine_group_list {
            group.bullet = fleet_ammo(group, template, data, &roster, true);
        }
        chapter.fleet_duties = request.fleet_duties;
        if !store_chapter(doc, &chapter) {
            return Err(());
        }
        Ok(chapter)
    })?;
    match result {
        Ok(chapter) => Some(FleetResponse {
            result: 0,
            current_chapter: Some(chapter.encode_to_vec()),
        }),
        Err(StoreError::Rejected(())) => Some(FleetResponse {
            result: 1,
            current_chapter: None,
        }),
        Err(StoreError::Persist(_)) => None,
    }
}

fn sortie_costs(oil: u64, item: u32) -> Vec<Cost> {
    let mut costs = vec![Cost {
        kind: DropKind::Resource,
        id: 2,
        count: oil,
    }];
    if item != 0 {
        costs.push(Cost {
            kind: DropKind::Item,
            id: item,
            count: 1,
        });
    }
    costs
}

fn chapter_unlocked(
    ctx: &Ctx<'_>,
    commander: Commander,
    id: u32,
    template: &Value,
    campaign: &proto::Sc13001,
) -> bool {
    campaign.chapter_list.iter().any(|chapter| chapter.id == id)
        || ctx
            .player_state
            .and_then(|state| {
                state.read(Some(commander.0), |doc| {
                    let cleared = |id| {
                        doc.chapter_progress
                            .get(&id)
                            .and_then(|bytes| proto::Chapterinfo::decode(bytes.as_slice()).ok())
                            .or_else(|| {
                                campaign
                                    .chapter_list
                                    .iter()
                                    .find(|chapter| chapter.id == id)
                                    .cloned()
                            })
                            .is_some_and(|chapter| chapter.progress >= 100)
                    };
                    doc.chapter_progress.contains_key(&id)
                        || (id == 102 && cleared(101))
                        || (num(template, "pre_story", 0) == 0
                            && template
                                .get("pre_chapter")
                                .and_then(Value::as_array)
                                .is_some_and(|groups| {
                                    groups.iter().filter_map(Value::as_array).any(|group| {
                                        !group.is_empty()
                                            && group.iter().all(|id| {
                                                id.as_u64()
                                                    .and_then(|id| u32::try_from(id).ok())
                                                    .is_some_and(|id| id == 0 || cleared(id))
                                            })
                                    })
                                }))
                })
            })
            .unwrap_or(false)
}

fn submarine_support_oil(data: &GameData, template: &Value, fleet: &proto::FleetInfo) -> u32 {
    let is_support_sub = num(template, "support_group_num", 0) > 0
        && fleet
            .support_team
            .iter()
            .any(|team| !team.ship_list.is_empty())
        && template
            .get("misc_arg")
            .and_then(Value::as_array)
            .is_some_and(|args| {
                args.iter().any(|arg| {
                    arg.get(0).and_then(Value::as_str) == Some("submarine_support")
                        && arg
                            .get(1)
                            .is_some_and(|value| !value.is_null() && value.as_bool() != Some(false))
                })
            });
    if is_support_sub {
        data.gameset("submarine_support_oil_consume")
            .and_then(|row| u32::try_from(row.key_value).ok())
            .unwrap_or(0)
    } else {
        0
    }
}

pub fn update_custom_fleet(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: CustomFleetRequest,
) -> Option<CustomFleetResponse> {
    let Some(template) = ctx
        .gamedata
        .and_then(|config| config.chapter_templates.get(&request.id))
    else {
        return Some(CustomFleetResponse { result: 1 });
    };
    let Ok(fleet) = proto::FleetInfo::decode(request.fleet.as_slice()) else {
        return Some(CustomFleetResponse { result: 1 });
    };
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        if !valid_fleet(&fleet, &owned(ctx, doc).ok_or(())?) {
            return Err(());
        }
        let formation = num(template, "formation", 0);
        let snapshot = ctx
            .snapshot
            .and_then(|s| proto::Sc13001::decode(s.payload(13001)?).ok());
        doc.chapter_elite = Some(
            crate::chapter::elite::update(doc.chapter_elite.as_ref(), snapshot, formation, fleet)
                .ok_or(())?,
        );
        Ok(())
    })?;
    Some(CustomFleetResponse {
        result: u32::from(result.is_err()),
    })
}
