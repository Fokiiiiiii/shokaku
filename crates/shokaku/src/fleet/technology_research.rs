use crate::{
    fleet::technology_start::TechnologyResearchState,
    inventory::ledger::{Drop, DropKind, Inventory, Ledger},
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{
        Cs63003, Cs63005, Cs63007, Cs63009, Dropinfo, Sc63004, Sc63006, Sc63008, Sc63010,
        Technologydrop, Technologyinfo, Technologyrefresh,
    },
};

const INVALID: u32 = 1;
const RESEARCH_POOL_ID: u32 = 2;
const REFRESH_TYPE: u32 = 1;
const SERVER_DAY_OFFSET_SECONDS: u32 = 8 * 60 * 60;
const MAX_FOCUS: u32 = 9;
const OFFER_CANDIDATES: [u32; 15] = [1, 2, 3, 4, 11, 12, 13, 14, 15, 16, 17, 18, 21, 22, 23];

pub struct FinishResearch;
impl Packet for FinishResearch {
    const REQUEST: u16 = 63003;
    const RESPONSE: u16 = 63004;
    type Request = Cs63003;
    type Response = Sc63004;
}

pub struct StopResearch;
impl Packet for StopResearch {
    const REQUEST: u16 = 63005;
    const RESPONSE: u16 = 63006;
    type Request = Cs63005;
    type Response = Sc63006;
}

pub struct RefreshResearch;
impl Packet for RefreshResearch {
    const REQUEST: u16 = 63007;
    const RESPONSE: u16 = 63008;
    type Request = Cs63007;
    type Response = Sc63008;
}

pub struct SetResearchFocus;
impl Packet for SetResearchFocus {
    const REQUEST: u16 = 63009;
    const RESPONSE: u16 = 63010;
    type Request = Cs63009;
    type Response = Sc63010;
}

pub(crate) fn next_offers(
    state: &mut TechnologyResearchState,
    seed: u32,
    data: Option<&crate::player::gamedata::GameData>,
) -> Vec<u32> {
    let mut candidates: Vec<_> = data
        .and_then(|data| data.world_table("technology_data_template"))
        .into_iter()
        .flatten()
        .filter(|(_, row)| row.get("blueprint_version").and_then(uint) == Some(state.focus.max(1)))
        .map(|(&id, _)| id)
        .collect();
    if candidates.is_empty() {
        candidates = OFFER_CANDIDATES.to_vec();
    }
    let mut random = seed ^ state.candidate_cursor.wrapping_mul(0x9e37_79b9);
    if random == 0 {
        random = 0xa341_316c;
    }
    for index in (1..candidates.len()).rev() {
        random ^= random << 13;
        random ^= random >> 17;
        random ^= random << 5;
        candidates.swap(index, random as usize % (index + 1));
    }
    candidates.truncate(5);
    let offers = candidates;
    state.candidate_cursor = state.candidate_cursor.wrapping_add(1);
    state.offers = offers.clone();
    offers
}

pub(crate) fn refresh_list(state: &TechnologyResearchState) -> Vec<Technologyrefresh> {
    if state.offers.is_empty() {
        return Vec::new();
    }
    vec![Technologyrefresh {
        id: RESEARCH_POOL_ID,
        target: state.focus,
        technologys: state
            .offers
            .iter()
            .map(|id| Technologyinfo {
                id: *id,
                time: if *id == state.tech_id && state.refresh_id == RESEARCH_POOL_ID {
                    state.finish_time
                } else {
                    0
                },
            })
            .collect(),
    }]
}

pub(crate) fn project_research(
    packet: &mut crate::proto::Sc63000,
    state: &TechnologyResearchState,
    now: u32,
) {
    packet.refresh_flag = u32::from(
        state.refreshed_day != 0
            && state.refreshed_day == now.saturating_add(SERVER_DAY_OFFSET_SECONDS) / 86_400,
    );
    let offers = refresh_list(state);
    for pool in offers {
        if let Some(existing) = packet.refresh_list.iter_mut().find(|row| row.id == pool.id) {
            *existing = pool;
        } else {
            packet.refresh_list.push(pool);
        }
    }
    if state.focus != 0
        && !packet
            .refresh_list
            .iter()
            .any(|pool| pool.id == RESEARCH_POOL_ID)
    {
        packet.refresh_list.push(Technologyrefresh {
            id: RESEARCH_POOL_ID,
            target: state.focus,
            technologys: Vec::new(),
        });
    }
    for pool in &mut packet.refresh_list {
        if pool.id == RESEARCH_POOL_ID {
            pool.target = state.focus;
        }
        for offer in &mut pool.technologys {
            offer.time = if state.refresh_id == pool.id && state.tech_id == offer.id {
                state.finish_time
            } else {
                0
            };
        }
    }
    if state.tech_id != 0 {
        let index = packet
            .refresh_list
            .iter()
            .position(|pool| pool.id == state.refresh_id)
            .unwrap_or_else(|| {
                packet.refresh_list.push(Technologyrefresh {
                    id: state.refresh_id,
                    target: state.focus,
                    technologys: Vec::new(),
                });
                packet.refresh_list.len() - 1
            });
        let pool = &mut packet.refresh_list[index];
        if !pool
            .technologys
            .iter()
            .any(|offer| offer.id == state.tech_id)
        {
            pool.technologys.push(Technologyinfo {
                id: state.tech_id,
                time: state.finish_time,
            });
        }
    }
}

fn uint(value: &serde_json::Value) -> Option<u32> {
    u32::try_from(value.as_u64()?).ok()
}

pub(crate) struct CatchupActivity {
    id: u32,
    end: u32,
    item: u32,
    cap: u32,
    baseline: u32,
}

fn active_catchup(
    data: &crate::player::gamedata::GameData,
    now: u32,
    region: &str,
) -> Option<CatchupActivity> {
    use crate::activity::permanent::timer_timestamp;
    data.world_table("activity_template")?
        .iter()
        .rev()
        .find_map(|(&id, row)| {
            if row.get("type").and_then(uint) != Some(69) {
                return None;
            }
            let timer = row.get("time")?.as_array()?;
            if timer.first()?.as_str()? != "timer" {
                return None;
            }
            let start = timer_timestamp(timer.get(1)?, region)?;
            let end = timer_timestamp(timer.get(2)?, region)?;
            if !(start..end).contains(&now) {
                return None;
            }
            let config = data.world_config(
                "activity_event_blueprint_catchup",
                uint(row.get("config_id")?)?,
            )?;
            let item = uint(row.get("config_client")?.get("itemid")?)?;
            if data.blueprint_strengthen_item(uint(config.get("char_choice")?)?) != Some(item) {
                return None;
            }
            Some(CatchupActivity {
                id,
                end,
                item,
                cap: uint(config.get("obtain_max")?)?,
                baseline: 0,
            })
        })
}

pub(crate) fn catchup_activity(
    data: &crate::player::gamedata::GameData,
    now: u32,
    region: &str,
    snapshot: &crate::login::snapshot::Snapshot,
) -> Option<CatchupActivity> {
    use prost::Message;
    let mut event = active_catchup(data, now, region)?;
    event.baseline = snapshot
        .payload(11200)
        .and_then(|bytes| crate::proto::Sc11200::decode(bytes).ok())
        .and_then(|packet| {
            packet
                .activity_list
                .into_iter()
                .find(|row| row.id == event.id)
        })
        .and_then(|row| row.data1)
        .unwrap_or_default();
    Some(event)
}

pub(crate) fn project_catchup_activity(
    packet: &mut crate::proto::Sc11200,
    data: &crate::player::gamedata::GameData,
    now: u32,
    region: &str,
    state: Option<&TechnologyResearchState>,
) {
    let event = active_catchup(data, now, region);
    packet.activity_list.retain(|row| {
        event.as_ref().is_some_and(|event| event.id == row.id)
            || data
                .activity_template(row.id)
                .and_then(|row| row.get("type"))
                .and_then(uint)
                != Some(69)
    });
    let Some(event) = event else { return };
    let index = packet
        .activity_list
        .iter()
        .position(|row| row.id == event.id);
    let row = if let Some(index) = index {
        &mut packet.activity_list[index]
    } else {
        packet.activity_list.push(crate::proto::Activityinfo {
            id: event.id,
            ..Default::default()
        });
        packet.activity_list.last_mut().unwrap()
    };
    row.stop_time = event.end;
    row.data1 = Some(
        state
            .and_then(|state| state.catchup_activity_counts.get(&event.id))
            .copied()
            .or(row.data1)
            .unwrap_or_default()
            .min(event.cap),
    );
}

pub(crate) fn catchup_bucket(
    data: &crate::player::gamedata::GameData,
    version: u32,
    target: u32,
) -> Option<(u32, u32)> {
    let row = data.world_config("technology_catchup_template", version)?;
    let contains = |name| {
        row.get(name)
            .and_then(serde_json::Value::as_array)
            .is_some_and(|values| values.iter().any(|value| uint(value) == Some(target)))
    };
    if !contains("char_choice") {
        return None;
    }
    if contains("ur_char") {
        Some((target, uint(row.get("obtain_max_per_ur")?)?))
    } else {
        Some((0, uint(row.get("obtain_max")?)?))
    }
}

pub(crate) fn seed_catchup(
    state: &mut TechnologyResearchState,
    snapshot: Option<&crate::login::snapshot::Snapshot>,
) {
    if state.catchup_selected {
        return;
    }
    if let Some(base) = snapshot.and_then(|snapshot| {
        use prost::Message;
        crate::proto::Sc63000::decode(snapshot.payload(63000)?).ok()
    }) {
        if state.catchup_version == 0 {
            state.catchup_version = base.catchup.version;
            state.catchup_target = base.catchup.target;
        }
        for version in base.catchup.pursuings {
            let counts = state.catchup_counts.entry(version.version).or_default();
            counts.entry(0).or_insert(version.number);
            for group in version.dr_numbers {
                counts.entry(group.id).or_insert(group.number);
            }
        }
    }
    state.catchup_selected = true;
}

pub(crate) fn settle_rewards(
    state: &mut TechnologyResearchState,
    data: &crate::player::gamedata::GameData,
    inventory: &Inventory,
    ledger: &mut Ledger,
    id: u32,
    seed: u32,
    event: Option<&CatchupActivity>,
) -> Result<Technologydrop, ()> {
    let project = data
        .world_config("technology_data_template", id)
        .ok_or(())?;
    let time = project.get("time").and_then(uint).unwrap_or(0);
    let mut reply = Technologydrop::default();
    let mut random = seed ^ id.wrapping_mul(0x9e37_79b9);
    let mut pick = |len: usize| {
        random = random.wrapping_mul(1664525).wrapping_add(1013904223);
        random as usize % len
    };
    for row in project
        .get("drop_client")
        .and_then(serde_json::Value::as_array)
        .into_iter()
        .flatten()
    {
        let Some(kind) = row.get(0).and_then(uint) else {
            continue;
        };
        let Some(item) = row.get(1).and_then(uint) else {
            continue;
        };
        let quantity = row.get(2).and_then(uint).unwrap_or(1);
        if item == 59001 {
            reply.common_list.push(Dropinfo {
                r#type: 1,
                id: 1,
                number: (time / 3600).max(1) * 100,
            });
            continue;
        }
        let mut pool = if kind == 2 {
            data.virtual_drop_pool(item)
        } else {
            Vec::new()
        };
        if item == 52004 && pool.is_empty() {
            pool = data
                .items()
                .filter(|item| item.r#type == Some(9) && item.rarity == Some(3))
                .map(|item| Dropinfo {
                    r#type: 2,
                    id: item.id,
                    number: 1,
                })
                .collect();
        }
        if pool.is_empty() && (kind == 1 || (kind == 2 && data.item(item).is_some())) {
            pool.push(Dropinfo {
                r#type: kind,
                id: item,
                number: 1,
            });
        }
        if !pool.is_empty() {
            let mut drop = pool[pick(pool.len())].clone();
            let units = match data.item(drop.id).and_then(|item| item.r#type) {
                Some(12) => (time / 7200).max(1),
                Some(9) => (time / 14400).max(1),
                _ => 1,
            };
            drop.number = drop.number.saturating_mul(quantity).saturating_mul(units);
            if matches!(drop.r#type, 1 | 2) && drop.number > 0 {
                reply.common_list.push(drop);
            }
        }
    }
    if let Some((group, cap)) = catchup_bucket(data, state.catchup_version, state.catchup_target)
        && let Some(item) = data.blueprint_strengthen_item(state.catchup_target)
    {
        let count = state
            .catchup_counts
            .entry(state.catchup_version)
            .or_default()
            .entry(group)
            .or_default();
        let gained = (time / 7200).max(1).min(cap.saturating_sub(*count));
        if gained != 0 {
            *count += gained;
            reply.catchup_list.push(Dropinfo {
                r#type: 2,
                id: item,
                number: gained,
            });
        }
    }
    if let Some(event) = event {
        let count = state
            .catchup_activity_counts
            .entry(event.id)
            .or_insert(event.baseline);
        let gained = (time / 7200).max(1).min(event.cap.saturating_sub(*count));
        if gained > 0 {
            *count += gained;
            reply.catchupact_list.push(Dropinfo {
                r#type: 2,
                id: event.item,
                number: gained,
            });
        }
    }
    let drops: Vec<_> = reply
        .common_list
        .iter()
        .chain(&reply.catchup_list)
        .chain(&reply.catchupact_list)
        .map(|drop| Drop {
            kind: DropKind::from_lua(drop.r#type),
            id: drop.id,
            count: u64::from(drop.number),
        })
        .collect();
    *ledger = inventory.grant(ledger, &drops).map_err(|_| ())?;
    Ok(reply)
}

pub fn finish(ctx: &Ctx<'_>, commander: Commander, req: Cs63003) -> Option<Sc63004> {
    let now = ctx.clock.unix_seconds();
    let snapshot = ctx.snapshot?;
    let resources = &snapshot.frame(11003)?.payload;
    let items = &snapshot.frame(15001)?.payload;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let state = doc.technology_research.get_or_insert_with(Default::default);
        if state.tech_id != req.tech_id
            || state.refresh_id != req.refresh_id
            || state.finish_time == 0
            || state.finish_time > now
        {
            return Err(());
        }
        let inventory = Inventory::from_login(resources, items).ok_or(())?;
        let ledger = doc.inventory.get_or_insert_with(Default::default);
        seed_catchup(state, Some(snapshot));
        let data = ctx.gamedata.ok_or(())?;
        let event = catchup_activity(data, now, &doc.region, snapshot);
        let drops = settle_rewards(
            state,
            data,
            &inventory,
            ledger,
            req.tech_id,
            now,
            event.as_ref(),
        )?;
        state.tech_id = 0;
        state.refresh_id = 0;
        state.finish_time = 0;
        next_offers(state, now, Some(data));
        Ok((refresh_list(state), drops))
    })?;
    Some(match result {
        Ok((refresh_list, drops)) => Sc63004 {
            result: 0,
            common_list: drops.common_list,
            refresh_list,
            drop_list: drops.drop_list,
            catchup_list: drops.catchup_list,
            catchupact_list: drops.catchupact_list,
        },
        Err(_) => Sc63004 {
            result: INVALID,
            common_list: Vec::new(),
            refresh_list: Vec::new(),
            drop_list: Vec::new(),
            catchup_list: Vec::new(),
            catchupact_list: Vec::new(),
        },
    })
}

pub fn stop(ctx: &Ctx<'_>, commander: Commander, req: Cs63005) -> Option<Sc63006> {
    let now = ctx.clock.unix_seconds();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let state = doc.technology_research.get_or_insert_with(Default::default);
        if state.tech_id != req.tech_id
            || state.refresh_id != req.refresh_id
            || state.finish_time == 0
            || state.finish_time <= now
        {
            return Err(());
        }
        state.tech_id = 0;
        state.refresh_id = 0;
        state.finish_time = 0;
        Ok(())
    })?;
    Some(Sc63006 {
        result: if result.is_ok() { 0 } else { INVALID },
    })
}

pub fn refresh(ctx: &Ctx<'_>, commander: Commander, req: Cs63007) -> Option<Sc63008> {
    let now = ctx.clock.unix_seconds();
    let today = now.saturating_add(SERVER_DAY_OFFSET_SECONDS) / 86_400;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let state = doc.technology_research.get_or_insert_with(Default::default);
        if req.r#type != REFRESH_TYPE
            || state.tech_id != 0
            || (state.refreshed_day != 0 && state.refreshed_day == today)
        {
            return Err(());
        }
        state.refreshed_day = today;
        next_offers(state, now, ctx.gamedata);
        Ok(refresh_list(state))
    })?;
    Some(match result {
        Ok(refresh_list) => Sc63008 {
            result: 0,
            refresh_list,
        },
        Err(_) => Sc63008 {
            result: INVALID,
            refresh_list: Vec::new(),
        },
    })
}

pub fn set_focus(ctx: &Ctx<'_>, commander: Commander, req: Cs63009) -> Option<Sc63010> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        if req.id != RESEARCH_POOL_ID || req.target > MAX_FOCUS {
            return Err(());
        }
        let state = doc.technology_research.get_or_insert_with(Default::default);
        state.focus = req.target;
        Ok(())
    })?;
    Some(Sc63010 {
        result: if result.is_ok() { 0 } else { INVALID },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offer_rotation_is_deterministic_and_persisted_in_state() {
        let mut state = TechnologyResearchState::default();
        let first = next_offers(&mut state, 1_700_000_000, None);
        let second = next_offers(&mut state, 1_700_000_000, None);
        assert_eq!(first.len(), 5);
        assert_eq!(second.len(), 5);
        assert!(first.iter().all(|id| OFFER_CANDIDATES.contains(id)));
        assert!(second.iter().all(|id| OFFER_CANDIDATES.contains(id)));
        assert_eq!(refresh_list(&state)[0].target, 0);
    }

    #[test]
    fn projects_grant_configured_rewards_and_cap_catchup_blueprints() {
        let Ok(path) = std::env::var("SHOKAKU_TEST_GAMEDATA") else {
            return;
        };
        let data = crate::player::gamedata::GameData::load(path).unwrap();
        let inventory = Inventory::default();
        let mut ledger = Ledger::default();
        let mut state = TechnologyResearchState {
            catchup_target: 29901,
            catchup_version: 1,
            catchup_counts: std::collections::BTreeMap::from([(
                1,
                std::collections::BTreeMap::from([(0, 299)]),
            )]),
            ..Default::default()
        };
        let first = settle_rewards(&mut state, &data, &inventory, &mut ledger, 1, 5, None).unwrap();
        assert!(
            first
                .common_list
                .iter()
                .any(|drop| drop.r#type == 1 && drop.number == 600)
        );
        assert!(
            first
                .common_list
                .iter()
                .any(|drop| (42001..=42006).contains(&drop.id))
        );
        assert_eq!(first.catchup_list[0].number, 1);
        let second =
            settle_rewards(&mut state, &data, &inventory, &mut ledger, 11, 5, None).unwrap();
        assert!(second.common_list.iter().all(|drop| drop.r#type != 1));
        assert!(second.catchup_list.is_empty());
        let packet = super::super::technology_queue_blueprint::catchup_projection(&state);
        assert_eq!(packet.pursuings[0].number, 300);
    }

    #[test]
    fn event_catchup_caps_rewards_and_projects_saved_progress() {
        let Ok(path) = std::env::var("SHOKAKU_TEST_GAMEDATA") else {
            return;
        };
        let data = crate::player::gamedata::GameData::load(path).unwrap();
        let config = data.activity_template(51688).unwrap();
        let start = crate::activity::permanent::timer_timestamp(&config["time"][1], "JP").unwrap();
        assert!(active_catchup(&data, start - 1, "JP").is_none());
        let mut event = active_catchup(&data, start, "JP").unwrap();
        assert_eq!((event.id, event.item, event.cap), (51688, 42065, 30));
        assert!(active_catchup(&data, event.end, "JP").is_none());
        let inventory = Inventory::default();
        let mut ledger = Ledger::default();
        let mut state = TechnologyResearchState::default();
        event.baseline = 29;
        let drops = settle_rewards(
            &mut state,
            &data,
            &inventory,
            &mut ledger,
            1,
            start,
            Some(&event),
        )
        .unwrap();
        assert_eq!(
            drops.catchupact_list,
            vec![Dropinfo {
                r#type: 2,
                id: 42065,
                number: 1
            }]
        );
        let mut state: TechnologyResearchState =
            serde_json::from_value(serde_json::to_value(state).unwrap()).unwrap();
        let before = ledger.clone();
        let drops = settle_rewards(
            &mut state,
            &data,
            &inventory,
            &mut ledger,
            1,
            start,
            Some(&event),
        )
        .unwrap();
        assert!(drops.catchupact_list.is_empty());
        assert_eq!(
            inventory.effective(&before).balance(DropKind::Item, 42065),
            1
        );
        assert_eq!(
            inventory.effective(&ledger).balance(DropKind::Item, 42065),
            1
        );
        let mut packet = crate::proto::Sc11200::default();
        project_catchup_activity(&mut packet, &data, start, "JP", Some(&state));
        assert_eq!(packet.activity_list[0].data1, Some(30));
        project_catchup_activity(&mut packet, &data, event.end, "JP", Some(&state));
        assert!(packet.activity_list.is_empty());
    }
}
