use super::roster::Roster;
use super::snapshot::Snapshot;
use crate::{
    inventory::ledger as inventory,
    player::document::PlayerDocument,
    protocol::{Frame, encode_frame},
};
use prost::Message;
use shokaku_core::wire::{WireField, WireMessage, WireValue};
use std::collections::BTreeSet;

pub fn project(
    snapshot: &Snapshot,
    id: u32,
    frame: &Frame,
    doc: &PlayerDocument,
    now: u32,
) -> Option<Vec<u8>> {
    project_with_grant(snapshot, id, frame, doc, now, None)
}

fn collection_awards(
    payload: &[u8],
    awards: &std::collections::BTreeMap<u32, u32>,
) -> Option<Vec<u8>> {
    if awards.is_empty() {
        return Some(payload.to_vec());
    }
    let mut message = WireMessage::parse(payload)?;
    let mut combined = std::collections::BTreeMap::<u32, Vec<u32>>::new();
    for field in message.fields.iter().filter(|field| field.tag == 4) {
        let WireValue::LengthDelimited(bytes) = &field.value else {
            continue;
        };
        let Some(info) = WireMessage::parse(bytes) else {
            continue;
        };
        let Some(id) = info
            .last_varint(1)
            .and_then(|value| u32::try_from(value).ok())
        else {
            continue;
        };
        let indexes = info
            .fields
            .iter()
            .filter(|field| field.tag == 2)
            .filter_map(|field| match field.value {
                WireValue::Varint(value) => u32::try_from(value).ok(),
                _ => None,
            });
        combined.entry(id).or_default().extend(indexes);
    }
    for (id, index) in awards {
        let indexes = combined.entry(*id).or_default();
        if !indexes.contains(index) {
            indexes.push(*index);
        }
        indexes.sort_unstable();
    }
    message.fields.retain(|field| field.tag != 4);
    for (id, indexes) in combined {
        let mut award = WireMessage::default();
        award.set_varint(1, u64::from(id));
        for index in indexes {
            award.fields.push(WireField {
                tag: 2,
                value: WireValue::Varint(u64::from(index)),
            });
        }
        message.fields.push(WireField {
            tag: 4,
            value: WireValue::LengthDelimited(award.encode()),
        });
    }
    Some(message.encode())
}

fn project_trophy_claims(
    payload: &[u8],
    mut claims: std::collections::BTreeMap<u32, u32>,
) -> Option<Vec<u8>> {
    let mut message = WireMessage::parse(payload)?;
    for field in message.fields.iter_mut().filter(|field| field.tag == 2) {
        if let WireValue::LengthDelimited(bytes) = &mut field.value {
            let mut medal = WireMessage::parse(bytes)?;
            if let Some(id) = medal.last_varint(1).and_then(|id| u32::try_from(id).ok())
                && let Some(timestamp) = claims.remove(&id)
            {
                medal.set_varint(3, u64::from(timestamp));
                *bytes = medal.encode();
            }
        }
    }
    for (id, timestamp) in claims {
        let medal = crate::proto::AchievementInfo {
            id,
            progress: 0,
            timestamp,
        };
        message.fields.push(WireField {
            tag: 2,
            value: WireValue::LengthDelimited(medal.encode_to_vec()),
        });
    }
    Some(message.encode())
}

pub fn project_with_grant(
    snapshot: &Snapshot,
    id: u32,
    frame: &Frame,
    doc: &PlayerDocument,
    now: u32,
    grant: Option<&crate::ship::grant::GrantPlan>,
) -> Option<Vec<u8>> {
    project_with_rules(
        snapshot,
        id,
        frame,
        doc,
        now,
        grant,
        &crate::player::rename::RenameRules::default(),
    )
}

pub fn project_with_rules(
    snapshot: &Snapshot,
    id: u32,
    frame: &Frame,
    doc: &PlayerDocument,
    now: u32,
    grant: Option<&crate::ship::grant::GrantPlan>,
    rules: &crate::player::rename::RenameRules,
) -> Option<Vec<u8>> {
    project_with_data(snapshot, id, frame, doc, now, grant, rules, None)
}

#[allow(clippy::too_many_arguments)]
pub fn project_with_data(
    snapshot: &Snapshot,
    id: u32,
    frame: &Frame,
    doc: &PlayerDocument,
    now: u32,
    grant: Option<&crate::ship::grant::GrantPlan>,
    rules: &crate::player::rename::RenameRules,
    data: Option<&crate::player::gamedata::GameData>,
) -> Option<Vec<u8>> {
    if snapshot.id != id
        || frame.packet_id != 11001
        || frame.marker != 0
        || WireMessage::parse(&frame.payload)?.last_varint(1).is_none()
    {
        return None;
    }
    let roster = Roster::new(snapshot, grant, doc).with_ship_index();
    let inventory = if let Some(ledger) = &doc.inventory {
        if ledger.deltas.is_empty() {
            None
        } else {
            let resources = &snapshot
                .frames
                .iter()
                .find(|f| f.packet_id == 11003)?
                .payload;
            let items = &snapshot
                .frames
                .iter()
                .find(|f| f.packet_id == 15001)?
                .payload;
            Some(inventory::Inventory::from_login(resources, items)?.effective(ledger))
        }
    } else {
        None
    };
    let gm_enabled = snapshot.gm_enabled();
    let gm_ship_frames = crate::gm::command::ship_frames(doc, &roster)?;
    let saved_ships = saved_ship_records(doc, &roster)?;
    let grant_frames = if let Some(plan) = grant {
        let mut records: Vec<_> = plan
            .ships
            .iter()
            .filter(|ship| roster.owned_ids().contains(&ship.id))
            .cloned()
            .collect();
        records.extend(saved_ships.iter().cloned());
        Some(plan.ship_frames_for(&records).ok()?)
    } else {
        None
    };
    let ship_list_changed = !doc.retired_ships.is_empty()
        || !doc.ship_advancement_removed.is_empty()
        || !doc.meta_ship_updates.is_empty()
        || !doc.regular_build_exchange_ships.is_empty()
        || !gm_ship_frames.is_empty()
        || doc
            .support_shop
            .as_ref()
            .is_some_and(|shop| !shop.ships.is_empty())
        || doc.technology_research.as_ref().is_some_and(|research| {
            research.blueprint_ship.is_some() || !research.unlocked_blueprint_ships.is_empty()
        });
    let mut output = Vec::new();
    let mut projected_ids = BTreeSet::new();
    let mut saved_ships = Some(saved_ships);
    let frames = snapshot.frames.iter().flat_map(|original| {
        std::iter::once((original, false)).chain(
            gm_ship_frames
                .iter()
                .filter(move |_| original.packet_id == 12001)
                .map(|frame| (frame, true)),
        )
    });
    for (original, gm_ship_frame) in frames {
        if !gm_ship_frame && let Some(frames) = &grant_frames {
            if original.packet_id == 12001 {
                for (packet_id, payload) in std::iter::once((12001, &frames.first))
                    .chain(frames.rest.iter().map(|payload| (12010, payload)))
                {
                    let payload = ships(payload, &roster, data)?;
                    let mut payload = project_ship_details(payload, packet_id, doc)?;
                    if ship_list_changed {
                        payload = unique_ship_records(payload, &mut projected_ids)?;
                    }
                    encode_login_frame(&mut output, packet_id, frame.packet_index, &payload)?;
                }
                continue;
            }
            if original.packet_id == 12010 {
                continue;
            }
        }
        let mut payload = original.payload.clone();
        if matches!(original.packet_id, 12001 | 12010)
            && (ship_list_changed
                || !doc.ship_max_level_updates.is_empty()
                || !doc.meta_ship_repairs.is_empty())
        {
            payload = super::snapshot::normalize_snapshot_ship_list(payload)?;
        }
        if original.packet_id == 16200 {
            payload = crate::shop::misc::project_month_shop(
                &payload,
                doc.month_shop.as_ref(),
                now,
                &doc.region,
            )?;
        }
        if original.packet_id == 33114 {
            let level = doc
                .gm
                .as_ref()
                .and_then(|gm| gm.commander_level)
                .or_else(|| {
                    snapshot
                        .authenticated_profile(id)
                        .map(|profile| profile.level)
                })?;
            payload = crate::world::state::login_state(level, doc.world.as_ref()).encode_to_vec();
        }
        if original.packet_id == 11200
            && let Some(data) = data
        {
            let mut activities = crate::proto::Sc11200::decode(payload.as_slice()).ok()?;
            if let Some(battle) = &doc.battle_packets {
                battle
                    .cooperative_progress
                    .project_activities(&mut activities);
            }
            crate::activity::operations::add_meta_activity(&mut activities, data);
            crate::activity::love_letter::project(&mut activities, data, now, &doc.region);
            crate::fleet::technology_research::project_catchup_activity(
                &mut activities,
                data,
                now,
                &doc.region,
                doc.technology_research.as_ref(),
            );
            payload = activities.encode_to_vec();
        }
        if original.packet_id == 11200
            && let Some(state) = &doc.activity_permanent
        {
            let mut permanent = crate::proto::Sc11200::decode(payload.as_slice()).ok()?;
            for (&id, bytes) in &state.fleets {
                if let Some(current) = permanent.activity_list.iter_mut().find(|row| row.id == id)
                    && let Ok(saved) = crate::proto::Activityinfo::decode(bytes.as_slice())
                {
                    current.group_list = saved.group_list;
                }
            }
            for &id in &state.running {
                let mut info = state
                    .fleets
                    .get(&id)
                    .and_then(|bytes| crate::proto::Activityinfo::decode(bytes.as_slice()).ok())
                    .unwrap_or(crate::proto::Activityinfo {
                        id,
                        stop_time: 0,
                        ..Default::default()
                    });
                info.id = id;
                if let Some(current) = permanent.activity_list.iter_mut().find(|row| row.id == id) {
                    *current = info;
                } else {
                    permanent.activity_list.push(info);
                }
            }
            for (&id, bytes) in &state.rerun_activities {
                let Ok(mut info) = crate::proto::Activityinfo::decode(bytes.as_slice()) else {
                    continue;
                };
                if info.stop_time != 0 && info.stop_time <= now {
                    continue;
                }
                if let Some(saved) = state
                    .fleets
                    .get(&id)
                    .and_then(|bytes| crate::proto::Activityinfo::decode(bytes.as_slice()).ok())
                {
                    info.group_list = saved.group_list;
                }
                if let Some(current) = permanent.activity_list.iter_mut().find(|row| row.id == id) {
                    *current = info;
                } else {
                    permanent.activity_list.push(info);
                }
            }
            state.project_operations(&mut permanent.activity_list);
            payload = permanent.encode_to_vec();
        }
        if original.packet_id == 11200
            && let Some(state) = &doc.gm_event
        {
            payload = crate::gm::event::project(&payload, state, now, data)?;
        }
        if original.packet_id == 11200
            && let Some(data) = data
        {
            payload =
                crate::player::exercise::project_activity(&payload, now, snapshot.region, data)?;
        }
        if original.packet_id == 11200
            && let Some(shop) = &doc.activity_shop_purchases
        {
            payload = shop.project_tickets(&payload)?;
        }
        if original.packet_id == 11210
            && let Some(state) = &doc.activity_permanent
        {
            let mut permanent = crate::proto::Sc11210::decode(payload.as_slice()).ok()?;
            permanent.permanent_activity = state.finished.iter().copied().collect();
            permanent.permanent_now = state.running.iter().copied().collect();
            permanent.progress = state
                .progress
                .iter()
                .map(|(&key, &value)| crate::proto::Kvdata { key, value })
                .collect();
            payload = permanent.encode_to_vec();
        }
        if original.packet_id == 22001
            && let Some(academy) = &doc.skill_academy
        {
            let mut packet = crate::proto::Sc22001::decode(payload.as_slice()).ok()?;
            packet.skill_class_list = academy
                .lessons
                .iter()
                .map(|(&room_id, lesson)| crate::proto::SkillClass {
                    room_id,
                    ship_id: lesson.ship_id,
                    start_time: lesson.start_time,
                    finish_time: lesson.finish_time,
                    skill_pos: lesson.skill_id,
                    exp: lesson.exp,
                })
                .collect();
            let region = crate::login::Region::parse(&doc.region)?;
            let day = crate::fleet::skill_academy::server_day(now, region);
            packet.daily_finish_buff_cnt = if academy.quick_finish_day == day {
                academy.quick_finishes
            } else {
                0
            };
            payload = packet.encode_to_vec();
        }
        if original.packet_id == 22300 && doc.commander_manual.is_some() {
            payload = crate::player::commander_manual::project(&payload, doc)?;
        }
        if original.packet_id == 11213
            && let Some(state) = &doc.activity_permanent
        {
            let mut rerun = crate::proto::Sc11213::decode(payload.as_slice()).ok()?;
            rerun.activity_re_timer_id = state.rerun_timer_id;
            rerun.activity_re_id = state.rerun_activity_id;
            rerun.finish_re_id = state.rerun_finished.iter().copied().collect();
            payload = rerun.encode_to_vec();
        }
        if original.packet_id == 14001
            && (doc.equipment.is_some() || !doc.equipment_inventory_deltas.is_empty())
        {
            payload = equipment(&payload, doc)?;
        }
        if original.packet_id == 14001
            && let Some(state) = &doc.spweapons
        {
            payload = crate::equipment::spweapon::project_bag(&payload, state)?;
        }
        if original.packet_id == 11003
            && let Some(level) = doc.mail_storage_level
        {
            let mut player = crate::proto::Sc11003::decode(payload.as_slice()).ok()?;
            player.mail_storeroom_lv = level;
            payload = player.encode_to_vec();
        }
        if original.packet_id == 30001
            && let Some(mailbox) = &doc.mailbox
        {
            payload = mailbox.counts().encode_to_vec();
        }
        if original.packet_id == 30101
            && let Some(state) = &doc.compensation
        {
            payload = crate::mail::compensation::login_notification(state, now)?.encode_to_vec();
        }
        if original.packet_id == 13000
            && (doc.chapter_session.is_some() || doc.chapter_repairs.is_some())
        {
            let mut message = WireMessage::parse(&payload)?;
            if let Some(chapter) = &doc.chapter_session {
                message.set_length_delimited(2, chapter.clone());
            }
            if doc.chapter_repairs.is_some() {
                message.set_varint(
                    1,
                    u64::from(crate::chapter::packets::repair_count(doc, now, None)),
                );
            }
            payload = message.encode();
        }
        if original.packet_id == 13001 && !doc.chapter_progress.is_empty() {
            let mut message = WireMessage::parse(&payload)?;
            message.fields.retain(|field| {
                if field.tag != 1 {
                    return true;
                }
                let WireValue::LengthDelimited(bytes) = &field.value else {
                    return true;
                };
                !WireMessage::parse(bytes)
                    .and_then(|row| row.last_varint(1))
                    .and_then(|id| u32::try_from(id).ok())
                    .is_some_and(|id| doc.chapter_progress.contains_key(&id))
            });
            for bytes in doc.chapter_progress.values() {
                message.fields.push(WireField {
                    tag: 1,
                    value: WireValue::LengthDelimited(bytes.clone()),
                });
            }
            payload = message.encode();
        }
        if original.packet_id == 13001 {
            payload = crate::chapter::packets::project_campaign_extras(payload, doc, now)?;
        }
        if original.packet_id == 13002
            && (!doc.commission_cancellations.is_empty()
                || !doc.commission_starts.is_empty()
                || !doc.commission_finished.is_empty()
                || !doc.commission_offers.is_empty()
                || !doc.commission_runs.is_empty()
                || doc.commission_daily.is_some())
        {
            payload = crate::operations::commission_run::projected_events(&payload, doc)?;
        }
        if original.packet_id == 63000
            && let Some(research) = &doc.technology_research
        {
            let mut state = crate::proto::Sc63000::decode(payload.as_slice()).ok()?;
            state.queue = crate::fleet::technology_queue_blueprint::queue_projection(research);
            if research.catchup_selected || research.catchup_version != 0 {
                let mut research = research.clone();
                crate::fleet::technology_research::seed_catchup(&mut research, Some(snapshot));
                state.catchup =
                    crate::fleet::technology_queue_blueprint::catchup_projection(&research);
            }
            crate::fleet::technology_research::project_research(&mut state, research, now);
            payload = state.encode_to_vec();
        }
        if original.packet_id == 64000
            && (doc.fleet_technology.is_some() || doc.fleet_technology_attr_additions.is_some())
        {
            let mut state = crate::proto::Sc64000::decode(payload.as_slice()).ok()?;
            if let Some(technology) = &doc.fleet_technology {
                state.tech_list = technology.projection();
            }
            if let Some(values) = &doc.fleet_technology_attr_additions {
                state.techset_list = values
                    .iter()
                    .map(|value| crate::proto::Techset {
                        ship_type: value.ship_type,
                        attr_type: value.attr_type,
                        set_value: value.set_value,
                    })
                    .collect();
            }
            payload = state.encode_to_vec();
        }
        if original.packet_id == 12001
            && let Some(saved) = saved_ships.take()
            && !saved.is_empty()
        {
            let mut message = WireMessage::parse(&payload)?;
            message
                .fields
                .extend(saved.into_iter().map(|ship| WireField {
                    tag: 1,
                    value: WireValue::LengthDelimited(ship.encode_to_vec()),
                }));
            payload = message.encode();
        }
        if original.packet_id == 12024
            && let Some(slots) = &doc.collected_build_slots
        {
            let mut state = crate::proto::Sc12024::decode(payload.as_slice()).ok()?;
            state.worklist_list = slots
                .iter()
                .map(|bytes| crate::proto::Buildinfo::decode(bytes.as_slice()).ok())
                .collect::<Option<Vec<_>>>()?;
            payload = state.encode_to_vec();
        }
        if original.packet_id == 12024
            && (doc.regular_build_exchange_count.is_some() || doc.ship_build_queue.is_some())
        {
            let mut state = crate::proto::Sc12024::decode(payload.as_slice()).ok()?;
            if let Some(exchange_count) = doc.regular_build_exchange_count {
                state.exchange_count = exchange_count;
            }
            if let Some(queue) = &doc.ship_build_queue {
                state.worklist_count = 2;
                state.worklist_list = queue
                    .entries
                    .iter()
                    .map(|entry| crate::proto::Buildinfo {
                        time: entry.duration,
                        finish_time: entry.finish_time,
                        build_id: entry.pool_id,
                    })
                    .collect();
            }
            payload = state.encode_to_vec();
        }
        if original.packet_id == 12024 && !doc.ship_builds.is_empty() {
            let mut state = crate::proto::Sc12024::decode(payload.as_slice()).ok()?;
            state.worklist_count = 2;
            state.worklist_list = crate::ship::packets::build_projection(
                &doc.ship_builds,
                &state.worklist_list,
                &doc.ship_build_updates,
            );
            if let Some(exchange_count) = doc.regular_build_exchange_count {
                state.exchange_count = exchange_count;
            }
            payload = state.encode_to_vec();
        }
        if original.packet_id == 63100
            && let Some(research) = &doc.technology_research
        {
            let mut state = crate::proto::Sc63100::decode(payload.as_slice()).ok()?;
            crate::fleet::technology_queue_blueprint::project_blueprints(&mut state, research);
            state.cold_time = research.blueprint_cold_time;
            let day = now.saturating_add(8 * 60 * 60) / 86_400;
            if research.blueprint_pursued_day == day {
                state.daily_catchup_strengthen = research.blueprint_pursued_count;
                state.daily_catchup_strengthen_ur = research.blueprint_pursued_ur_count;
            } else {
                state.daily_catchup_strengthen = 0;
                state.daily_catchup_strengthen_ur = 0;
            }
            payload = state.encode_to_vec();
        }
        if original.packet_id == 50000
            && let Some(state) = &doc.friend_social
        {
            payload = crate::social::friend_social::project(&payload, state)?;
        }
        if original.packet_id == 50000 && gm_enabled {
            payload = crate::gm::friend::project(&payload, snapshot.region())?;
        }
        if original.packet_id == 25001
            && let Some(state) = &doc.meowfficer
        {
            let message = crate::proto::Sc25001 {
                commanders: state
                    .commanders
                    .iter()
                    .map(|(id, cat)| crate::meowfficer::overview::commander_info(*id, cat))
                    .collect(),
                r#box: state
                    .boxes
                    .iter()
                    .map(crate::meowfficer::overview::box_info)
                    .collect(),
                usage_count: state.usage_count,
                presets: state
                    .presets
                    .iter()
                    .map(crate::meowfficer::overview::preset_info)
                    .collect(),
            };
            payload = prost::Message::encode_to_vec(&message);
        }
        if original.packet_id == 25001
            && let Some(economy) = &doc.meowfficer_economy
        {
            let mut message = WireMessage::parse(&payload)?;
            message.set_varint(
                3,
                u64::from(crate::meowfficer::economy::usage(
                    &economy.purchase,
                    now,
                    &doc.region,
                )),
            );
            payload = message.encode();
        }
        if original.packet_id == 26120
            && let Some(push) = &doc.game_room_push
        {
            if !crate::wire::has_fields(
                push,
                <crate::proto::Sc26120 as crate::packet::Required>::REQUIRED,
            ) {
                return None;
            }
            let mut state = crate::proto::Sc26120::decode(push.as_slice()).ok()?;
            if doc.game_room_month.is_some_and(|month| {
                month != crate::minigame::game_room_settlement::month(now, &doc.region)
            }) {
                state.monthly_ticket = 0;
            }
            crate::minigame::game_room_coin::refresh(
                &mut state,
                doc.game_room_coin_week,
                now,
                &doc.region,
            );
            payload = state.encode_to_vec();
        }
        if original.packet_id == 13201
            && let Some(battle) = &doc.battle_packets
        {
            payload = crate::chapter::battle_packets::project_daily(&payload, battle, now)?;
        }
        if original.packet_id == 13201
            && (doc.chapter_daily.is_some() || !doc.chapter_clear_days.is_empty())
        {
            payload = crate::chapter::packets::project_hard_daily(&payload, doc, now)?;
        }
        if original.packet_id == 19001 {
            if let Some(backyard) = &doc.backyard {
                payload = crate::backyard::ops::project_snapshot(&backyard.snapshot)?;
            }
            if let Some(data) = data {
                let mut dorm = crate::proto::Sc19001::decode(payload.as_slice()).ok()?;
                crate::backyard::ops::add_starter_furniture(&mut dorm, data);
                payload = dorm.encode_to_vec();
            }
        }
        if let (Some(plan), Some(frames)) = (grant, &grant_frames) {
            if original.packet_id == 12201 {
                payload = frames.skins.first()?.clone();
            }
            if original.packet_id == 11003 {
                let mut message = WireMessage::parse(&payload)?;
                message.set_varint(10, u64::from(plan.dock_capacity));
                payload = message.encode();
            }
        }
        if original.packet_id == 12201
            && let Some(rewards) = doc.mini_game_shop.as_ref().map(|shop| &shop.skin_rewards)
            && !rewards.is_empty()
        {
            payload = crate::minigame::shop::project_skin_rewards(&payload, rewards)?;
        }
        if original.packet_id == 12201
            && let Some(gm) = &doc.gm
            && !gm.skins.is_empty()
        {
            payload = crate::gm::command::project_skins(&payload, &gm.skins)?;
        }
        if matches!(original.packet_id, 12001 | 12010) {
            payload = ships(&payload, &roster, data)?;
            payload = project_ship_details(payload, original.packet_id, doc)?;
            if ship_list_changed {
                payload = unique_ship_records(payload, &mut projected_ids)?;
            }
        }
        if original.packet_id == 11003
            && let Some(capacity) = snapshot.equipment_capacity()
        {
            let mut message = WireMessage::parse(&payload)?;
            if message.last_varint(11) != Some(u64::from(capacity)) {
                message.set_varint(11, u64::from(capacity));
                payload = message.encode();
            }
        }
        if matches!(original.packet_id, 11000 | 11002) {
            let mut message = WireMessage::parse(&payload)?;
            message.set_varint(1, u64::from(now));
            message.set_varint(2, u64::from(super::monday_reference(snapshot.region)));
            payload = message.encode();
        }
        if original.packet_id == 12101
            && let Some(groups) = &doc.fleet_groups
        {
            payload = crate::fleet::formation::snapshot_payload(&payload, groups)?;
        }
        if original.packet_id == 28000 {
            payload = crate::dorm3d::overview::project(
                &payload,
                doc.dorm3d.as_ref().unwrap_or(&Default::default()),
                now,
                snapshot.region,
            )?;
        }
        if original.packet_id == 11003
            && let Some(dorm3d) = &doc.dorm3d
        {
            payload = crate::dorm3d::overview::project_livingarea_cover(&payload, dorm3d)?;
        }
        if original.packet_id == 11003
            && let Some(social) = &doc.ship_social
        {
            let mut message = WireMessage::parse(&payload)?;
            message.fields.retain(|field| field.tag != 31);
            message
                .fields
                .extend(social.display_medals.iter().map(|medal| WireField {
                    tag: 31,
                    value: WireValue::Varint(u64::from(*medal)),
                }));
            payload = message.encode();
        }
        if original.packet_id == 11003
            && let Some(attire) = &doc.attire
        {
            payload = crate::player::attire_packets::project(&payload, attire)?;
        }
        if original.packet_id == 11003
            && let Some(charge) = &doc.charge_state
            && charge.ming_shi_exp_added > 0
        {
            let mut message = WireMessage::parse(&payload)?;
            let base = message.last_varint(24).unwrap_or_default();
            message.set_varint(
                24,
                base.saturating_add(u64::from(charge.ming_shi_exp_added)),
            );
            payload = message.encode();
        }
        if original.packet_id == 20201 {
            if let Some(data) = data {
                payload = crate::activity::task_progress::login_tasks(
                    snapshot,
                    data,
                    now,
                    doc.activity_task_progress.as_ref(),
                )?;
            } else if let Some(progress) = &doc.activity_task_progress {
                payload = crate::activity::task_progress::project(&payload, progress)?;
            }
        }
        if original.packet_id == 11003
            && let Some(charge) = &doc.charge_state
            && (charge.month_left_date != 0
                || !charge.combat_ui.is_empty()
                || !charge.icon_frames.is_empty())
        {
            payload = crate::shop::charge::project_profile(&payload, charge, now)?;
        }
        if original.packet_id == 11200
            && let Some(charge) = &doc.charge_state
            && !charge.passes.is_empty()
        {
            payload = crate::shop::charge::project_passes(&payload, charge, now)?;
        }
        if original.packet_id == 20101 && (doc.tasks.is_some() || data.is_some()) {
            payload = crate::activity::tasks::project_weekly(
                &payload,
                doc.tasks.as_ref(),
                now,
                snapshot.region,
                crate::proto::Sc11003::decode(snapshot.payload(11003)?)
                    .ok()?
                    .level,
                data,
            )?;
        }
        if original.packet_id == 20001 {
            payload = crate::activity::tasks::project_at(
                &payload,
                doc.tasks.as_ref(),
                now,
                snapshot.region,
            )?;
        }
        if original.packet_id == 20001
            && let Some(research) = &doc.technology_research
            && !research.task_progress.is_empty()
        {
            use prost::Message;
            let mut state = crate::proto::Sc20001::decode(payload.as_slice()).ok()?;
            for task in &mut state.info {
                if task.submit_time == 0
                    && let Some(progress) = research.task_progress.get(&task.id)
                {
                    task.progress = task.progress.max(*progress);
                }
            }
            payload = state.encode_to_vec();
        }
        if original.packet_id == 20001 {
            let dorm_task_id = data
                .and_then(crate::dorm3d::weekly::config)
                .map(|(id, _, _)| id);
            payload = crate::dorm3d::weekly::project(
                &payload,
                &original.payload,
                doc.dorm3d.as_ref(),
                dorm_task_id,
                now,
                snapshot.region,
            )?;
        }
        if original.packet_id == 11003 {
            if let Some(id) = doc.educate_character {
                let mut wire = WireMessage::parse(&payload)?;
                wire.set_varint(46, u64::from(id));
                payload = wire.encode();
            }
            if let Some(count) = doc.commission_completion_count {
                let mut wire = WireMessage::parse(&payload)?;
                wire.set_varint(16, u64::from(count));
                payload = wire.encode();
            }
            if let Some(room) = doc.chat_room_id {
                let mut wire = WireMessage::parse(&payload)?;
                wire.set_varint(19, u64::from(room));
                payload = wire.encode();
            }
            if let Some(level) = doc.gm.as_ref().and_then(|gm| gm.commander_level) {
                payload = crate::gm::command::project_level(&payload, level)?;
            }
            if let Some(progress) = &doc.exercise_npc {
                payload = crate::operations::exercise_npc::project(&payload, progress)?;
            }
            if let Some(progress) = &doc.main_tutorial {
                payload = crate::player::profile_routes::project(&payload, progress)?;
            }
            if let Some(profile) = &doc.main_profile {
                payload = crate::player::profile::project(&payload, profile)?;
            }
            if let Some(guide) = &doc.guide_progress {
                payload = crate::player::guide_progress::project(&payload, guide)?;
            }
            if let Some(id) = doc.oath_ship {
                let mut wire = WireMessage::parse(&payload)?;
                wire.set_varint(43, u64::from(id));
                payload = wire.encode();
            }
            if let Some(tutorial) = &doc.tutorial {
                payload = crate::player::tutorial::project(&payload, tutorial)?;
            }
            if let Some(until) = doc.guild_wait_until {
                let mut message = WireMessage::parse(&payload)?;
                message.set_varint(26, u64::from(if until > now { until } else { 0 }));
                payload = message.encode();
            }
            if let Some(state) = &doc.appreciation {
                payload = crate::player::appreciation::project(&payload, state)?;
            }
            if let Some(manga) = &doc.manga {
                use prost::Message;
                let player = shokaku_core::proto::Sc11003::decode(payload.as_slice()).ok()?;
                let mut wire = WireMessage::parse(&payload)?;
                for (tag, mut marks, changes) in [
                    (39, player.cartoon_read_mark, &manga.read),
                    (40, player.cartoon_collect_mark, &manga.liked),
                ] {
                    if !changes.is_empty() {
                        crate::social::manga::apply_marks(&mut marks, changes);
                        wire.fields.retain(|field| field.tag != tag);
                        wire.fields.extend(marks.into_iter().map(|mark| WireField {
                            tag,
                            value: WireValue::Varint(u64::from(mark)),
                        }));
                    }
                }
                payload = wire.encode();
            }
            if let Some(inv) = &inventory {
                payload = inventory::project_resources(&payload, inv)?;
            }
            if let Some(state) = &doc.gm_event {
                payload = crate::gm::event::project_shop_currency(&payload, state, now)?;
            }
            if let Some(battle) = &doc.battle_packets {
                payload = battle.cooperative_progress.project(&payload, data)?;
            }
            if let Some(name) = doc.commander.as_ref().and_then(|c| c.name.as_ref()) {
                let mut m = WireMessage::parse(&payload)?;
                m.set_length_delimited(2, name.as_bytes().to_vec());
                payload = m.encode();
            }
            if let Some(setting) = &doc.random_flagship {
                let mut m = WireMessage::parse(&payload)?;
                m.set_varint(41, u64::from(setting.mode));
                payload = m.encode();
            }
            if let Some(commander) = &doc.commander {
                if commander.forced_rename_pending == Some(false) {
                    payload = crate::player::rename::clear_illegal_name_flag(&payload)?;
                }
                let mut m = WireMessage::parse(&payload)?;
                if commander.renamed_at != 0 {
                    let deadline = commander.renamed_at.saturating_add(rules.cooldown);
                    let mut found = false;
                    for field in &mut m.fields {
                        if field.tag == 29
                            && let WireValue::LengthDelimited(bytes) = &mut field.value
                        {
                            let mut cd = WireMessage::parse(bytes)?;
                            if cd.last_varint(1) == Some(1) {
                                cd.set_varint(2, u64::from(deadline));
                                *bytes = cd.encode();
                                found = true;
                            }
                        }
                    }
                    if !found {
                        let mut cd = WireMessage::default();
                        cd.set_varint(1, 1);
                        cd.set_varint(2, u64::from(deadline));
                        m.fields.push(WireField {
                            tag: 29,
                            value: WireValue::LengthDelimited(cd.encode()),
                        });
                    }
                }
                payload = m.encode();
            }
        }
        if original.packet_id == 17001
            && let Some(data) = data
        {
            let mut message = WireMessage::parse(&payload)?;
            let mut known: std::collections::BTreeSet<u32> = message
                .repeated(3)
                .filter_map(|v| {
                    WireMessage::parse(v.as_bytes()?)?
                        .last_varint(1)
                        .and_then(|id| u32::try_from(id).ok())
                })
                .collect();
            let mut transformed = crate::proto::Sc17001::decode(payload.as_slice())
                .map(|collection| {
                    collection
                        .transform_list
                        .into_iter()
                        .collect::<std::collections::BTreeSet<_>>()
                })
                .unwrap_or_default();
            for &id in roster.owned_ids() {
                let Some(ship) = roster
                    .ship_bytes(id)
                    .and_then(|bytes| crate::proto::Shipinfo::decode(bytes.as_slice()).ok())
                else {
                    continue;
                };
                let Some(template) = data.ship_template(ship.template_id) else {
                    continue;
                };
                if !transformed.contains(&template.group_type)
                    && crate::ship::skin::remoulded(data, template.group_type, &ship)
                {
                    transformed.insert(template.group_type);
                    message.fields.push(WireField {
                        tag: 6,
                        value: WireValue::Varint(u64::from(template.group_type)),
                    });
                }
                if known.insert(template.group_type) {
                    let entry = crate::proto::ShipStatisticsInfo {
                        id: template.group_type,
                        star: template.star.unwrap_or(0),
                        heart_flag: 0,
                        heart_count: 0,
                        marry_flag: ship.propose,
                        intimacy_max: ship.intimacy,
                        lv_max: ship.level,
                    };
                    message.fields.push(WireField {
                        tag: 3,
                        value: WireValue::LengthDelimited(entry.encode_to_vec()),
                    });
                }
            }
            payload = message.encode();
        }
        if original.packet_id == 17001
            && (!doc.ship_likes.is_empty()
                || !doc.oath_groups.is_empty()
                || !doc.collection_awards.is_empty()
                || doc
                    .ship_collection
                    .as_ref()
                    .is_some_and(|state| !state.awards.is_empty()))
        {
            let mut message = WireMessage::parse(&payload)?;
            for field in &mut message.fields {
                if field.tag != 3 {
                    continue;
                }
                if let WireValue::LengthDelimited(bytes) = &mut field.value {
                    let mut ship = WireMessage::parse(bytes)?;
                    if let Some(id) = ship.last_varint(1).and_then(|id| u32::try_from(id).ok()) {
                        if doc.ship_likes.contains(&id) {
                            ship.set_varint(3, 1);
                        }
                        if doc.oath_groups.contains(&id) {
                            ship.set_varint(5, 1);
                        }
                        *bytes = ship.encode();
                    }
                }
            }
            for (&id, &claimed) in &doc.collection_awards {
                let mut found = false;
                for field in &mut message.fields {
                    if field.tag != 4 {
                        continue;
                    }
                    if let WireValue::LengthDelimited(bytes) = &mut field.value {
                        let mut award = WireMessage::parse(bytes)?;
                        if award.last_varint(1) == Some(u64::from(id)) {
                            let existing: std::collections::BTreeSet<u32> = award
                                .repeated(2)
                                .filter_map(|value| {
                                    value
                                        .as_varint()
                                        .and_then(|index| u32::try_from(index).ok())
                                })
                                .collect();
                            for index in 1..=claimed {
                                if !existing.contains(&index) {
                                    award.fields.push(WireField {
                                        tag: 2,
                                        value: WireValue::Varint(u64::from(index)),
                                    });
                                }
                            }
                            *bytes = award.encode();
                            found = true;
                            break;
                        }
                    }
                }
                if !found {
                    let mut award = WireMessage::default();
                    award.set_varint(1, u64::from(id));
                    for index in 1..=claimed {
                        award.fields.push(WireField {
                            tag: 2,
                            value: WireValue::Varint(u64::from(index)),
                        });
                    }
                    message.fields.push(WireField {
                        tag: 4,
                        value: WireValue::LengthDelimited(award.encode()),
                    });
                }
            }
            payload = message.encode();
        }
        if original.packet_id == 17001 {
            let claims = doc
                .p17_social
                .iter()
                .flat_map(|state| &state.trophy_claims)
                .chain(
                    doc.social_extra_packets
                        .iter()
                        .flat_map(|state| &state.trophy_claims),
                )
                .map(|(&id, &timestamp)| (id, timestamp))
                .collect::<std::collections::BTreeMap<_, _>>();
            if !claims.is_empty() {
                payload = project_trophy_claims(&payload, claims)?;
            }
        }
        if original.packet_id == 11003 && !doc.cryptolalia_unlocked.is_empty() {
            let mut message = WireMessage::parse(&payload)?;
            let mut known = std::collections::BTreeSet::new();
            for field in &message.fields {
                if field.tag == 45
                    && let Some(id) = field
                        .value
                        .as_varint()
                        .and_then(|id| u32::try_from(id).ok())
                {
                    known.insert(id);
                }
            }
            for &id in &doc.cryptolalia_unlocked {
                if known.insert(id) {
                    message.fields.push(WireField {
                        tag: 45,
                        value: WireValue::Varint(u64::from(id)),
                    });
                }
            }
            payload = message.encode();
            if let Some(state) = &doc.ship_collection {
                payload = collection_awards(&payload, &state.awards)?;
            }
        }
        if original.packet_id == 15001
            && let Some(data) = data
        {
            payload = crate::activity::tasks::project_reward_limits(
                &payload,
                snapshot,
                doc.tasks.as_ref(),
                data,
                now,
            )?;
        }
        if original.packet_id == 15001
            && let Some(inv) = &inventory
        {
            payload = inventory::project_items(&payload, inv)?;
            if let Some(mailbox) = &doc.mailbox
                && (!mailbox.used_letter_groups.is_empty()
                    || !mailbox.received_letter_groups.is_empty())
            {
                payload = crate::mail::love_letter_repair::project_bag(&payload, mailbox)?;
            }
        }
        if original.packet_id == 14101 && !doc.equipment_skin_deltas.is_empty() {
            payload = inventory::project_equipment_skins(&payload, &doc.equipment_skin_deltas)?;
        }
        if original.packet_id == 22001
            && let Some(academy) = &doc.academy
        {
            payload =
                crate::fleet::naval_academy::project_academy(&payload, academy, &doc.region, now)?;
        }
        if original.packet_id == 22300 && (doc.handbook.is_some() || data.is_some()) {
            payload = crate::fleet::tactical_lessons::project_handbooks_with_data(
                &payload,
                doc.handbook.as_ref(),
                data,
            )?;
        }
        if original.packet_id == 11200 && !doc.shop_activity_points.is_empty() {
            let mut activities = crate::proto::Sc11200::decode(payload.as_slice()).ok()?;
            for activity in &mut activities.activity_list {
                if let Some(points) = doc.shop_activity_points.get(&activity.id) {
                    activity.data1 =
                        Some(activity.data1.unwrap_or_default().saturating_add(*points));
                }
            }
            payload = activities.encode_to_vec();
        }
        if matches!(original.packet_id, 11003 | 12201 | 14001 | 22001)
            && let Some(shop) = &doc.normal_shop
        {
            payload =
                crate::shop::normal::project(&payload, original.packet_id, shop, &doc.region, now)?;
        }
        if !ship_list_changed
            && (grant.is_some() || !roster.owned_ids().is_empty())
            && let Some(tag) = ship_count_tag(original.packet_id)
        {
            payload = set_ship_count(payload, tag, roster.owned_ids().len())?;
        }
        encode_login_frame(
            &mut output,
            original.packet_id,
            frame.packet_index,
            &payload,
        )?;
    }
    if ship_list_changed {
        update_ship_counts(&mut output, projected_ids.len())?;
    }
    Some(output)
}

pub(crate) fn equipment(payload: &[u8], doc: &PlayerDocument) -> Option<Vec<u8>> {
    let mut payload = payload.to_vec();
    if !doc.equipment_inventory_deltas.is_empty() {
        let mut equipment = crate::proto::Sc14001::decode(payload.as_slice()).ok()?;
        for (&id, &delta) in &doc.equipment_inventory_deltas {
            let row = equipment.equip_list.iter_mut().find(|row| row.id == id);
            if let Some(row) = row {
                row.count = u32::try_from(i64::from(row.count).checked_add(delta)?).ok()?;
            } else if delta > 0 {
                equipment.equip_list.push(crate::proto::Equipinfo {
                    id,
                    count: u32::try_from(delta).ok()?,
                });
            } else {
                return None;
            }
        }
        equipment.equip_list.retain(|row| row.count > 0);
        payload = equipment.encode_to_vec();
    }
    if let Some(state) = &doc.equipment {
        payload = crate::equipment::upgrade::project(&payload, state)?;
    }
    Some(payload)
}

fn encode_login_frame(
    output: &mut Vec<u8>,
    packet_id: u16,
    index: u16,
    payload: &[u8],
) -> Option<()> {
    if let Some(frame) = encode_frame(packet_id, index, payload) {
        output.extend(frame);
        return Some(());
    }
    if !matches!(packet_id, 12001 | 12010) {
        return None;
    }
    let mut packet_id = packet_id;
    let mut batch = Vec::new();
    for field in WireMessage::parse(payload)?.fields {
        let bytes = WireMessage {
            fields: vec![field],
        }
        .encode();
        if batch.len() + bytes.len() > usize::from(u16::MAX) - 5 {
            output.extend(encode_frame(packet_id, index, &batch)?);
            packet_id = 12010;
            batch.clear();
        }
        batch.extend(bytes);
    }
    output.extend(encode_frame(packet_id, index, &batch)?);
    Some(())
}

fn saved_ship_records(
    doc: &PlayerDocument,
    roster: &Roster<'_>,
) -> Option<Vec<crate::proto::Shipinfo>> {
    let research = doc.technology_research.as_ref();
    research
        .into_iter()
        .flat_map(|state| state.blueprint_ships())
        .chain(doc.regular_build_exchange_ships.values())
        .chain(doc.support_shop.iter().flat_map(|shop| shop.ships.values()))
        .chain(doc.meta_ship_updates.values())
        .map(|bytes| crate::proto::Shipinfo::decode(bytes.as_slice()).ok())
        .filter(|ship| {
            ship.as_ref().is_none_or(|ship| {
                roster.owned_ids().contains(&ship.id) && !roster.is_base_ship(ship.id)
            })
        })
        .collect()
}

fn unique_ship_records(payload: Vec<u8>, ids: &mut BTreeSet<u32>) -> Option<Vec<u8>> {
    let mut message = WireMessage::parse(&payload)?;
    let count = message.fields.len();
    message.fields.retain(|field| {
        field.tag != 1
            || field
                .value
                .as_bytes()
                .and_then(WireMessage::parse)
                .and_then(|ship| u32::try_from(ship.last_varint(1)?).ok())
                .is_some_and(|id| ids.insert(id))
    });
    Some(if message.fields.len() == count {
        payload
    } else {
        message.encode()
    })
}

fn project_ship_details(
    mut payload: Vec<u8>,
    packet_id: u16,
    doc: &PlayerDocument,
) -> Option<Vec<u8>> {
    if let Some(academy) = &doc.academy {
        payload = crate::fleet::naval_academy::project_ship_updates(&payload, academy)?;
    }
    if let Some(state) = &doc.spweapons {
        payload = crate::equipment::spweapon::project_ships(&payload, packet_id, state)?;
    }
    if !doc.ship_max_level_updates.is_empty() || !doc.meta_ship_repairs.is_empty() {
        let mut message = crate::proto::Sc12001::decode(payload.as_slice()).ok()?;
        for ship in &mut message.shiplist {
            if let Some(level) = doc.ship_max_level_updates.get(&ship.id) {
                ship.max_level = *level;
            }
            if let Some(repairs) = doc.meta_ship_repairs.get(&ship.id) {
                ship.meta_repair_list = repairs.clone();
            }
        }
        payload = message.encode_to_vec();
    }
    Some(payload)
}

fn ship_count_tag(packet_id: u16) -> Option<u32> {
    match packet_id {
        11002 => Some(3),
        11003 => Some(23),
        _ => None,
    }
}

fn set_ship_count(payload: Vec<u8>, tag: u32, count: usize) -> Option<Vec<u8>> {
    let mut message = WireMessage::parse(&payload)?;
    if message.last_varint(tag) == Some(count as u64) {
        return Some(payload);
    }
    message.set_varint(tag, count as u64);
    Some(message.encode())
}

fn update_ship_counts(output: &mut Vec<u8>, count: usize) -> Option<()> {
    let mut count_frames = Vec::new();
    let mut input = output.as_slice();
    while !input.is_empty() {
        let start = output.len() - input.len();
        let packet = crate::protocol::read_frame(&mut input).ok()??;
        if let Some(tag) = ship_count_tag(packet.packet_id) {
            count_frames.push((start..output.len() - input.len(), packet, tag));
        }
    }
    for (range, packet, tag) in count_frames.into_iter().rev() {
        let payload = set_ship_count(packet.payload, tag, count)?;
        output.splice(
            range,
            encode_frame(packet.packet_id, packet.packet_index, &payload)?,
        );
    }
    Some(())
}

fn ships(
    payload: &[u8],
    roster: &Roster<'_>,
    data: Option<&crate::player::gamedata::GameData>,
) -> Option<Vec<u8>> {
    let mut message = WireMessage::parse(payload)?;
    message.fields.retain(|field| {
        if field.tag != 1 {
            return true;
        }
        field
            .value
            .as_bytes()
            .and_then(WireMessage::parse)
            .and_then(|ship| ship.last_varint(1))
            .and_then(|id| u32::try_from(id).ok())
            .is_some_and(|id| roster.owned_ids().contains(&id))
    });
    for field in &mut message.fields {
        if field.tag != 1 {
            continue;
        }
        let Some(bytes) = field.value.as_bytes() else {
            continue;
        };
        let mut ship = WireMessage::parse(bytes)?;
        let Some(id) = ship.last_varint(1).and_then(|v| u32::try_from(v).ok()) else {
            continue;
        };
        if let Some(bytes) = roster.ship_update(id) {
            ship = WireMessage::parse(bytes)?;
        }
        if let Some(progress) = roster
            .development_ship(id)
            .and_then(|bytes| crate::proto::Shipinfo::decode(bytes).ok())
        {
            ship.set_varint(2, u64::from(progress.template_id));
            ship.fields
                .retain(|field| field.tag != 9 && field.tag != 13);
            ship.fields
                .extend(progress.transform_list.into_iter().map(|value| WireField {
                    tag: 9,
                    value: WireValue::LengthDelimited(value.encode_to_vec()),
                }));
            ship.fields
                .extend(progress.strength_list.into_iter().map(|value| WireField {
                    tag: 13,
                    value: WireValue::LengthDelimited(value.encode_to_vec()),
                }));
        }
        if let Some(view) = roster.ship(id) {
            crate::ship::equipment_upgrade::project(&mut ship, &view.equipment_upgrades)?;
            if let Some(slots) = roster.document_ship_equipment(id) {
                let mut pos = 0;
                for field in &mut ship.fields {
                    if field.tag == 5 {
                        pos += 1;
                        let Some(bytes) = field.value.as_bytes() else {
                            continue;
                        };
                        let mut equip = WireMessage::parse(bytes)?;
                        if let Some(id) = slots.get(&pos) {
                            equip.set_varint(1, u64::from(*id));
                            field.value = WireValue::LengthDelimited(equip.encode());
                        }
                    }
                }
            }
            if !view.equipment.is_empty() {
                crate::ship::equipment_build_quick::project_ship(&mut ship, &view.equipment)?;
            }
            if view.intimacy != 0 {
                ship.set_varint(11, u64::from(view.intimacy));
            }
            for (&shadow, &skin) in &view.skin_shadow_list {
                let mut exists = false;
                for field in &mut ship.fields {
                    if field.tag == 24
                        && let WireValue::LengthDelimited(bytes) = &mut field.value
                    {
                        let mut kv = WireMessage::parse(bytes)?;
                        if kv.last_varint(1) == Some(u64::from(shadow)) {
                            kv.set_varint(2, u64::from(skin));
                            *bytes = kv.encode();
                            exists = true;
                        }
                    }
                }
                if !exists {
                    let mut kv = WireMessage::default();
                    kv.set_varint(1, u64::from(shadow));
                    kv.set_varint(2, u64::from(skin));
                    ship.fields.push(WireField {
                        tag: 24,
                        value: WireValue::LengthDelimited(kv.encode()),
                    });
                }
            }
            if let Some(time) = view.oath_time {
                ship.set_varint(16, u64::from(time));
            }
            if let Some(value) = view.locked {
                ship.set_varint(8, u64::from(value));
            }
            if let Some(name) = view.name_override {
                ship.set_length_delimited(17, name.as_bytes().to_vec());
                ship.set_varint(18, u64::from(view.rename_time_override.unwrap_or_default()));
            }
            if let Some(value) = view.preference {
                ship.set_varint(20, u64::from(value));
            }
            if let Some(skin_id) = view.skin_id
                && view.skin_shadow.unwrap_or_default() == 0
            {
                ship.set_varint(15, u64::from(skin_id));
            }
            if let Some(phantoms) = view.phantoms {
                ship.fields.retain(|field| field.tag != 25);
                for shadow in phantoms {
                    ship.fields.push(WireField {
                        tag: 25,
                        value: WireValue::Varint(u64::from(shadow)),
                    });
                }
            }
        }
        let bytes = ship.encode();
        field.value = WireValue::LengthDelimited(match data {
            Some(data) => crate::fleet::skill_academy::project_missing_skills(&bytes, data)?,
            None => bytes,
        });
    }
    Some(message.encode())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collection_awards_merge_into_login_snapshot() {
        let original = crate::proto::Sc17001 {
            ship_award_list: vec![crate::proto::ShipStatisticsAward {
                id: 1,
                award_index: vec![1],
            }],
            daily_discuss: 5,
            ..crate::proto::Sc17001::default()
        }
        .encode_to_vec();
        let projected = collection_awards(&original, &[(1, 2), (3, 1)].into()).unwrap();
        let result = crate::proto::Sc17001::decode(projected.as_slice()).unwrap();
        assert_eq!(result.daily_discuss, 5);
        assert_eq!(
            result
                .ship_award_list
                .iter()
                .map(|award| (award.id, award.award_index.clone()))
                .collect::<Vec<_>>(),
            vec![(1, vec![1, 2]), (3, vec![1])]
        );
    }

    #[test]
    fn technology_research_is_restored_in_the_login_frame() {
        let source = crate::proto::Sc63000 {
            refresh_list: Vec::new(),
            refresh_flag: 0,
            catchup: crate::proto::Technologycatchup {
                version: 1,
                target: 0,
                pursuings: Vec::new(),
            },
            queue: Vec::new(),
        }
        .encode_to_vec();
        let snapshot = Snapshot {
            region: crate::login::Region::Jp,
            id: 1,
            frames: vec![Frame {
                marker: 0,
                packet_id: 63000,
                packet_index: 0,
                payload: source,
            }],
            owned_ship_ids: BTreeSet::new(),
            ship_rename_info: BTreeMap::new(),
        };
        let doc = PlayerDocument {
            technology_research: Some(crate::fleet::technology_start::TechnologyResearchState {
                tech_id: 31,
                refresh_id: 4,
                finish_time: 21_601,
                queue: vec![
                    crate::fleet::technology_queue_blueprint::ResearchQueueEntry {
                        id: 32,
                        finish_time: 10_801,
                    },
                ],
                ..Default::default()
            }),
            ..Default::default()
        };
        let request = Frame {
            marker: 0,
            packet_id: 11001,
            packet_index: 8,
            payload: vec![8, 1],
        };
        let output = project(&snapshot, 1, &request, &doc, 1).unwrap();
        let frame = crate::protocol::read_frame(&mut output.as_slice())
            .unwrap()
            .unwrap();
        let state = crate::proto::Sc63000::decode(frame.payload.as_slice()).unwrap();
        assert_eq!(
            state.refresh_list,
            [crate::proto::Technologyrefresh {
                id: 4,
                target: 0,
                technologys: vec![crate::proto::Technologyinfo {
                    id: 31,
                    time: 21_601,
                }],
            }]
        );
        assert_eq!(
            state.queue,
            [crate::proto::Technologyinfo {
                id: 32,
                time: 10_801,
            }]
        );
    }
    use crate::{
        login::Region,
        player::document::{ShipProgress, ShipSkin},
    };
    use prost::Message;
    use shokaku_core::proto::{Sc12001, Shipinfo};
    use std::collections::{BTreeMap, BTreeSet};

    fn timestamp(snapshot: &Snapshot) -> u32 {
        snapshot
            .frames
            .iter()
            .find(|frame| frame.packet_id == 11000)
            .and_then(|frame| WireMessage::parse(&frame.payload))
            .and_then(|message| message.last_varint(1))
            .and_then(|value| u32::try_from(value).ok())
            .unwrap()
    }

    #[test]
    fn projects_configured_rename_cooldown() {
        let snapshot = Snapshot {
            region: Region::Jp,
            id: 1,
            frames: vec![Frame {
                marker: 0,
                packet_id: 11003,
                packet_index: 0,
                payload: crate::proto::Sc11003::default().encode_to_vec(),
            }],
            owned_ship_ids: BTreeSet::new(),
            ship_rename_info: BTreeMap::new(),
        };
        let request = Frame {
            marker: 0,
            packet_id: 11001,
            packet_index: 8,
            payload: vec![8, 0],
        };
        let doc = PlayerDocument {
            commander: Some(crate::player::document::Commander {
                renamed_at: 100,
                ..Default::default()
            }),
            ..Default::default()
        };
        let rules = crate::player::rename::RenameRules {
            cooldown: 60,
            ..Default::default()
        };
        let output = project_with_rules(&snapshot, 1, &request, &doc, 101, None, &rules).unwrap();
        let frame = crate::protocol::read_frame(&mut output.as_slice())
            .unwrap()
            .unwrap();
        let player = crate::proto::Sc11003::decode(frame.payload.as_slice()).unwrap();
        assert_eq!(
            player
                .cd_list
                .iter()
                .find(|cd| cd.key == 1)
                .unwrap()
                .timestamp,
            160
        );
    }

    #[test]
    fn game_room_push_override_replaces_only_the_login_sync_frame() {
        let base = crate::proto::Sc26120 {
            weekly_free: 1,
            monthly_ticket: 2,
            rooms: vec![],
            pay_coin_count: 3,
            first_enter: 0,
        };
        let replacement = crate::proto::Sc26120 {
            weekly_free: 4,
            monthly_ticket: 5,
            rooms: vec![],
            pay_coin_count: 6,
            first_enter: 1,
        };
        let snapshot = Snapshot {
            region: Region::Jp,
            id: 1,
            frames: vec![Frame {
                marker: 0,
                packet_id: 26120,
                packet_index: 0,
                payload: base.encode_to_vec(),
            }],
            owned_ship_ids: BTreeSet::new(),
            ship_rename_info: BTreeMap::new(),
        };
        let request = Frame {
            marker: 0,
            packet_id: 11001,
            packet_index: 8,
            payload: vec![8, 1],
        };
        let doc = PlayerDocument {
            game_room_push: Some(replacement.encode_to_vec()),
            ..Default::default()
        };
        let output = project(&snapshot, 1, &request, &doc, 0).unwrap();
        let frame = crate::protocol::read_frame(&mut output.as_slice())
            .unwrap()
            .unwrap();
        let actual = crate::proto::Sc26120::decode(frame.payload.as_slice()).unwrap();
        assert_eq!(actual.weekly_free, 4);
        assert_eq!(actual.monthly_ticket, 5);
        assert_eq!(actual.pay_coin_count, 6);
        assert_eq!(actual.first_enter, 1);
    }

    #[test]
    fn collection_projection_includes_saved_and_initial_ships() {
        let dir =
            std::env::temp_dir().join(format!("projection-collection-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for (name, value) in [
            ("gameset", "{}"),
            ("item_data_statistics", "{}"),
            (
                "ship_data_statistics",
                r#"{"10":{"name":"A","nationality":1},"20":{"name":"B","nationality":1}}"#,
            ),
            (
                "ship_data_template",
                r#"{"10":{"group_type":1},"20":{"group_type":7}}"#,
            ),
            ("ship_skin_template", "{}"),
        ] {
            std::fs::write(dir.join(format!("{name}.json")), value).unwrap();
        }
        let data = crate::player::gamedata::GameData::load(&dir).unwrap();
        let initial = crate::proto::Shipinfo {
            id: 1,
            template_id: 10,
            level: 2,
            intimacy: 5000,
            ..Default::default()
        };
        let added = crate::proto::Shipinfo {
            id: 2,
            template_id: 20,
            level: 1,
            intimacy: 5000,
            ..Default::default()
        };
        let snapshot = Snapshot {
            region: Region::Jp,
            id: 1,
            frames: vec![
                Frame {
                    marker: 0,
                    packet_id: 12001,
                    packet_index: 0,
                    payload: crate::proto::Sc12001 {
                        shiplist: vec![initial],
                    }
                    .encode_to_vec(),
                },
                Frame {
                    marker: 0,
                    packet_id: 17001,
                    packet_index: 0,
                    payload: crate::proto::Sc17001::default().encode_to_vec(),
                },
            ],
            owned_ship_ids: BTreeSet::from([1]),
            ship_rename_info: Default::default(),
        };
        let mut doc = PlayerDocument::default();
        doc.regular_build_exchange_ships
            .insert(2, added.encode_to_vec());
        let request = Frame {
            marker: 0,
            packet_id: 11001,
            packet_index: 0,
            payload: vec![8, 1],
        };
        let result = project_with_data(
            &snapshot,
            1,
            &request,
            &doc,
            0,
            None,
            &Default::default(),
            Some(&data),
        )
        .unwrap();
        let mut input = result.as_slice();
        let mut groups = BTreeSet::new();
        while let Some(frame) = crate::protocol::read_frame(&mut input).unwrap() {
            if frame.packet_id == 17001 {
                groups.extend(
                    crate::proto::Sc17001::decode(frame.payload.as_slice())
                        .unwrap()
                        .ship_info_list
                        .into_iter()
                        .map(|entry| entry.id),
                );
            }
        }
        assert_eq!(groups, BTreeSet::from([1, 7]));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn imported_ship_state_allows_sync_after_receiving_a_built_ship() {
        use super::super::new_account::{NewAccount, generate_created_without_data};
        use crate::proto::{Sc12001, Shipinfo};
        use crate::protocol::read_frame;

        let mut original = generate_created_without_data(
            NewAccount {
                name: "Commander".into(),
                ship_id: 301051,
                account_id: 1,
                now: 1_700_000_000,
            },
            Region::Jp,
        )
        .unwrap();
        let first = original
            .frames
            .iter_mut()
            .find(|frame| frame.packet_id == 12001)
            .unwrap();
        let mut ships = WireMessage::parse(&first.payload).unwrap();
        let WireValue::LengthDelimited(bytes) = &mut ships.fields[0].value else {
            panic!("missing ship");
        };
        let mut ship = WireMessage::parse(bytes).unwrap();
        ship.remove(7);
        ship.set_length_delimited(7, vec![8, 0, 16, 1]);
        *bytes = ship.encode();
        first.payload = ships.encode();
        let path = std::env::temp_dir().join(format!("projection-imported-{}", std::process::id()));
        let fixture: Vec<u8> = original
            .frames
            .iter()
            .flat_map(|frame| {
                encode_frame(frame.packet_id, frame.packet_index, &frame.payload).unwrap()
            })
            .collect();
        std::fs::write(&path, fixture).unwrap();
        let snapshot = Snapshot::load(&path, Region::Jp, 1).unwrap();
        std::fs::remove_file(path).unwrap();
        let added = Shipinfo {
            id: 4,
            template_id: 301051,
            ..Default::default()
        };
        let mut doc = PlayerDocument::default();
        doc.regular_build_exchange_ships
            .insert(4, added.encode_to_vec());
        let request = Frame {
            marker: 0,
            packet_id: 11001,
            packet_index: 0,
            payload: vec![8, 0],
        };
        let output = project(&snapshot, 1, &request, &doc, 1_700_000_000).unwrap();
        let mut input = output.as_slice();
        let mut ships = Vec::new();
        while let Some(frame) = read_frame(&mut input).unwrap() {
            if matches!(frame.packet_id, 12001 | 12010) {
                ships.extend(Sc12001::decode(frame.payload.as_slice()).unwrap().shiplist);
            }
            if frame.packet_id == 11002 {
                assert_eq!(
                    WireMessage::parse(&frame.payload).unwrap().last_varint(3),
                    Some(4)
                );
            }
        }
        assert_eq!(
            ships.iter().map(|ship| ship.id).collect::<Vec<_>>(),
            [1, 2, 3, 4]
        );
    }

    #[test]
    fn login_splits_oversized_ship_lists_without_losing_records() {
        let payload = WireMessage {
            fields: (0..4)
                .map(|id| WireField {
                    tag: 1,
                    value: WireValue::LengthDelimited(vec![id; 20_000]),
                })
                .collect(),
        }
        .encode();
        let mut output = Vec::new();
        encode_login_frame(&mut output, 12001, 1, &payload).unwrap();
        let mut input = output.as_slice();
        let first = crate::protocol::read_frame(&mut input).unwrap().unwrap();
        let second = crate::protocol::read_frame(&mut input).unwrap().unwrap();
        assert_eq!([first.packet_id, second.packet_id], [12001, 12010]);
        assert_eq!([first.payload, second.payload].concat(), payload);
        assert!(input.is_empty());
    }

    #[test]
    fn login_sync_omits_retired_and_consumed_ships_and_reports_the_remaining_count() {
        use crate::proto::{Sc12001, Shipinfo};
        use crate::ship::grant::{self as ship_grant, GrantConfig};

        let ships: Vec<_> = (1..=3)
            .map(|id| Shipinfo {
                id,
                ..Default::default()
            })
            .collect();
        let snapshot = Snapshot {
            region: Region::Jp,
            id: 1,
            frames: [
                (11003, vec![0xb8, 1, 3]),
                (
                    12001,
                    Sc12001 {
                        shiplist: ships.clone(),
                    }
                    .encode_to_vec(),
                ),
                (11002, vec![0x18, 3]),
            ]
            .into_iter()
            .map(|(packet_id, payload)| Frame {
                marker: 0,
                packet_id,
                packet_index: 0,
                payload,
            })
            .collect(),
            owned_ship_ids: BTreeSet::from([1, 2, 3]),
            ship_rename_info: Default::default(),
        };
        let dir = std::env::temp_dir().join(format!("projection-retired-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for name in [
            "gameset",
            "item_data_statistics",
            "ship_data_statistics",
            "ship_skin_template",
        ] {
            std::fs::write(dir.join(format!("{name}.json")), "{}").unwrap();
        }
        for (name, value) in [
            ("ship_level", r#"{"125":{"level":125}}"#),
            ("intimacy_template", r#"{"7":{"upper_bound":20000}}"#),
        ] {
            std::fs::write(dir.join(format!("{name}.json")), value).unwrap();
        }
        let data = crate::player::gamedata::GameData::load(&dir).unwrap();
        std::fs::remove_dir_all(dir).unwrap();
        let mut grant = ship_grant::build(&data, &GrantConfig::default()).unwrap();
        let advanced_ship = ships[0].encode_to_vec();
        grant.ships = ships;
        let doc = PlayerDocument {
            retired_ships: BTreeSet::from([1]),
            ship_advancement: std::collections::BTreeMap::from([(1, advanced_ship)]),
            ship_advancement_removed: BTreeSet::from([2]),
            ..Default::default()
        };
        let request = Frame {
            marker: 0,
            packet_id: 11001,
            packet_index: 1,
            payload: vec![8, 0],
        };
        for grant in [None, Some(&grant)] {
            let bytes = project_with_grant(&snapshot, 1, &request, &doc, 0, grant).unwrap();
            let mut input = bytes.as_slice();
            let profile = crate::protocol::read_frame(&mut input).unwrap().unwrap();
            let ships = crate::protocol::read_frame(&mut input).unwrap().unwrap();
            let done = crate::protocol::read_frame(&mut input).unwrap().unwrap();
            assert_eq!(
                WireMessage::parse(&profile.payload)
                    .unwrap()
                    .last_varint(23),
                Some(1)
            );
            let ships = Sc12001::decode(ships.payload.as_slice()).unwrap().shiplist;
            assert_eq!(ships.iter().map(|ship| ship.id).collect::<Vec<_>>(), [3]);
            assert_eq!(
                WireMessage::parse(&done.payload).unwrap().last_varint(3),
                Some(1)
            );
        }
    }

    #[test]
    fn grant_projection_replaces_ships_and_projects_overrides() {
        use crate::{
            player::gamedata::GameData,
            ship::grant::{self as ship_grant, GrantConfig},
        };
        use shokaku_core::proto::{Sc12010, Sc12201};
        let dir = std::env::temp_dir().join(format!("projection-grant-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for (name, value) in [
            ("gameset", "{}"),
            ("item_data_statistics", "{}"),
            (
                "ship_data_statistics",
                r#"{"10":{"name":"A","nationality":1}}"#,
            ),
            (
                "ship_data_template",
                r#"{"10":{"group_type":1,"star":1,"energy":150}}"#,
            ),
            ("ship_data_group", r#"{"1":{"group_type":1}}"#),
            ("skill_data_template", "{}"),
            (
                "ship_skin_template",
                r#"{"21":{"name":"skin","ship_group":1,"skin_type":0}}"#,
            ),
            ("ship_level", r#"{"125":{"level":125}}"#),
            ("intimacy_template", r#"{"7":{"upper_bound":20000}}"#),
        ] {
            std::fs::write(dir.join(format!("{name}.json")), value).unwrap();
        }
        let data = GameData::load(&dir).unwrap();
        let config = GrantConfig {
            retrofit: ship_grant::Retrofit::None,
            strength: ship_grant::Retrofit::None,
            ..GrantConfig::default()
        };
        let mut grant = ship_grant::build(&data, &config).unwrap();
        let base = grant.ships[0].clone();
        grant.ships = (1..=251)
            .map(|id| {
                let mut s = base.clone();
                s.id = id;
                s
            })
            .collect();
        let frames: Vec<_> = [11000, 11002, 11003, 12001, 15001, 12010, 12201, 17001]
            .into_iter()
            .map(|packet_id| Frame {
                marker: 0,
                packet_id,
                packet_index: 0,
                payload: vec![],
            })
            .collect();
        let snapshot = Snapshot {
            region: Region::Jp,
            id: 1,
            frames,
            owned_ship_ids: BTreeSet::new(),
            ship_rename_info: Default::default(),
        };
        let mut doc = PlayerDocument::default();
        doc.ship_locks.insert(1, true);
        doc.ship_names.insert(
            1,
            ShipProgress {
                name: "name".into(),
                rename_time: 123,
            },
        );
        doc.ship_preferences.insert(1, 2);
        doc.ship_skins.insert(
            1,
            ShipSkin {
                skin_id: 21,
                skin_shadow: 0,
            },
        );
        let request = Frame {
            marker: 0,
            packet_id: 11001,
            packet_index: 7,
            payload: vec![8, 1],
        };
        let bytes = project_with_grant(&snapshot, 1, &request, &doc, 0, Some(&grant)).unwrap();
        let mut input = bytes.as_slice();
        let mut result = Vec::new();
        while let Some(frame) = crate::protocol::read_frame(&mut input).unwrap() {
            assert_eq!(frame.packet_index, 7);
            result.push(frame);
        }
        assert_eq!(
            result.iter().map(|f| f.packet_id).collect::<Vec<_>>(),
            vec![11000, 11002, 11003, 12001, 12010, 15001, 12201, 17001]
        );
        assert_eq!(
            WireMessage::parse(&result[1].payload)
                .unwrap()
                .last_varint(3),
            Some(251)
        );
        let player = WireMessage::parse(&result[2].payload).unwrap();
        assert_eq!(player.last_varint(23), Some(251));
        assert_eq!(player.last_varint(10), Some(u64::from(grant.dock_capacity)));
        let first = Sc12001::decode(result[3].payload.as_slice()).unwrap();
        assert_eq!(first.shiplist.len(), 101);
        let ship = &first.shiplist[0];
        assert_eq!(
            (
                ship.is_locked,
                ship.name.as_deref(),
                ship.change_name_timestamp,
                ship.common_flag,
                ship.skin_id
            ),
            (1, Some("name"), Some(123), Some(2), 21)
        );
        assert_eq!(
            Sc12010::decode(result[4].payload.as_slice())
                .unwrap()
                .ship_list
                .len(),
            150
        );
        assert!(result[3..=4].iter().all(|f| f.payload.len() <= 65530));
        let skins = Sc12201::decode(result[6].payload.as_slice()).unwrap();
        assert_eq!(
            skins
                .skin_list
                .iter()
                .map(|s| (s.id, s.time))
                .collect::<Vec<_>>(),
            vec![(21, 0)]
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn shadow_skin_projection_preserves_independent_selections() {
        use shokaku_core::proto::Kvdata;
        let ship = Shipinfo {
            id: 7,
            skin_id: 10,
            skin_shadow_list: vec![Kvdata { key: 1, value: 11 }],
            ..Default::default()
        };
        let payload = Sc12001 {
            shiplist: vec![ship],
        }
        .encode_to_vec();
        let snapshot = Snapshot {
            region: Region::Jp,
            id: 1,
            frames: vec![Frame {
                marker: 0,
                packet_id: 12001,
                packet_index: 0,
                payload: payload.clone(),
            }],
            owned_ship_ids: [7].into(),
            ship_rename_info: Default::default(),
        };
        let mut doc = PlayerDocument::default();
        doc.ship_skins.insert(
            7,
            ShipSkin {
                skin_id: 20,
                skin_shadow: 0,
            },
        );
        doc.ship_shadow_skins.insert(7, [(1, 21), (4, 24)].into());
        let roster = Roster::new(&snapshot, None, &doc);
        let projected =
            Sc12001::decode(ships(&payload, &roster, None).unwrap().as_slice()).unwrap();
        let ship = &projected.shiplist[0];
        assert_eq!(ship.skin_id, 20);
        assert_eq!(
            ship.skin_shadow_list,
            vec![Kvdata { key: 1, value: 21 }, Kvdata { key: 4, value: 24 }]
        );
    }

    #[test]
    fn projection_tags_do_not_overlap() {
        let projections: &[&[(u16, u32)]] = &[
            &[(11003, 2)],
            &[(11003, 5)],
            &[(11003, 41)],
            &[(15001, 1)],
            &[(12101, 1)],
            &[(12001, 1), (12010, 1)],
            &[(17001, 3)],
        ];
        let mut tags = BTreeSet::new();
        for projection in projections {
            for tag in *projection {
                assert!(tags.insert(*tag));
            }
        }
    }

    #[test]
    fn ship_projection_preserves_fields_and_order() {
        let ship = Shipinfo {
            id: 7,
            skin_id: 12,
            ..Default::default()
        };
        let source = Sc12001 {
            shiplist: vec![ship],
        }
        .encode_to_vec();
        let mut outer = WireMessage::parse(&source).unwrap();
        outer.fields.insert(
            0,
            WireField {
                tag: 77,
                value: WireValue::Varint(99),
            },
        );
        let mut doc = PlayerDocument::default();
        doc.ship_locks.insert(7, true);
        doc.ship_names.insert(
            7,
            ShipProgress {
                name: "name".into(),
                rename_time: 123,
            },
        );
        doc.ship_preferences.insert(7, 1);
        doc.ship_skins.insert(
            7,
            ShipSkin {
                skin_id: 42,
                skin_shadow: 2,
            },
        );
        let snapshot = Snapshot {
            region: crate::login::Region::Jp,
            id: 1,
            frames: vec![Frame {
                marker: 0,
                packet_id: 12001,
                packet_index: 0,
                payload: outer.encode(),
            }],
            owned_ship_ids: BTreeSet::from([7]),
            ship_rename_info: Default::default(),
        };
        let roster = Roster::new(&snapshot, None, &doc);
        let result =
            WireMessage::parse(&ships(&snapshot.frames[0].payload, &roster, None).unwrap())
                .unwrap();
        assert_eq!(result.fields[0], outer.fields[0]);
        let nested = WireMessage::parse(result.length_delimited(1).unwrap()).unwrap();
        assert_eq!(nested.last_varint(8), Some(1));
        assert_eq!(nested.last_varint(18), Some(123));
        assert_eq!(nested.last_varint(20), Some(1));
        let shadow = WireMessage::parse(nested.length_delimited(24).unwrap()).unwrap();
        assert_eq!(shadow.last_varint(1), Some(2));
        assert_eq!(shadow.last_varint(2), Some(42));
    }

    #[test]
    fn projects_inventory_and_commander_with_unknown_fields() {
        use crate::inventory::ledger::{Delta, DropKind, Ledger};
        use crate::player::document::Commander;
        use shokaku_core::proto::{Iteminfo, Resource, Sc11003, Sc15001};
        use std::collections::BTreeMap;
        let mut player = Sc11003 {
            name: "old".into(),
            ..Default::default()
        };
        player.resource_list.push(Resource { r#type: 1, num: 10 });
        let bag = Sc15001 {
            item_list: vec![Iteminfo { id: 8, count: 5 }],
            ..Default::default()
        };
        let mut resource_wire = WireMessage::parse(&player.encode_to_vec()).unwrap();
        resource_wire.fields.insert(
            0,
            WireField {
                tag: 99,
                value: WireValue::Varint(77),
            },
        );
        let frames = vec![
            Frame {
                marker: 0,
                packet_id: 11003,
                packet_index: 0,
                payload: resource_wire.encode(),
            },
            Frame {
                marker: 0,
                packet_id: 15001,
                packet_index: 0,
                payload: bag.encode_to_vec(),
            },
        ];
        let snapshot = Snapshot {
            region: crate::login::Region::Jp,
            id: 1,
            frames,
            owned_ship_ids: BTreeSet::new(),
            ship_rename_info: BTreeMap::new(),
        };
        let doc = PlayerDocument {
            commander: Some(Commander {
                name: Some("new".into()),
                renamed_at: 0,
                ..Commander::default()
            }),
            inventory: Some(Ledger {
                deltas: vec![
                    Delta {
                        kind: DropKind::Resource,
                        id: 1,
                        amount: -3,
                    },
                    Delta {
                        kind: DropKind::Item,
                        id: 8,
                        amount: 2,
                    },
                ],
            }),
            ..Default::default()
        };
        let request = Frame {
            marker: 0,
            packet_id: 11001,
            packet_index: 4,
            payload: vec![8, 1],
        };
        let output = project(&snapshot, 1, &request, &doc, 0).unwrap();
        let mut reader = output.as_slice();
        let player = crate::protocol::read_frame(&mut reader).unwrap().unwrap();
        let wire = WireMessage::parse(&player.payload).unwrap();
        assert_eq!(wire.fields[0], resource_wire.fields[0]);
        let player = Sc11003::decode(player.payload.as_slice()).unwrap();
        assert_eq!(player.name, "new");
        assert_eq!(player.resource_list[0].num, 7);
        let bag = crate::protocol::read_frame(&mut reader).unwrap().unwrap();
        assert_eq!(
            Sc15001::decode(bag.payload.as_slice()).unwrap().item_list[0].count,
            7
        );
    }

    #[test]
    fn empty_document_matches_fixture_bytes() {
        let Ok(path) = std::env::var("SHOKAKU_TEST_SNAPSHOT_FILE") else {
            return;
        };
        let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
        let request = Frame {
            marker: 0,
            packet_id: 11001,
            packet_index: 7,
            payload: vec![8, 1],
        };
        let actual = project(
            &snapshot,
            190001,
            &request,
            &PlayerDocument::default(),
            timestamp(&snapshot),
        )
        .unwrap();
        let mut expected = Vec::new();
        for frame in &snapshot.frames {
            let payload = if frame.packet_id == 11000 {
                let mut message = WireMessage::parse(&frame.payload).unwrap();
                message.set_varint(2, u64::from(super::super::monday_reference(Region::Jp)));
                message.encode()
            } else {
                frame.payload.clone()
            };
            expected.extend(encode_frame(frame.packet_id, 7, &payload).unwrap());
        }
        assert_eq!(actual, expected);
    }

    #[test]
    fn projects_current_time_into_both_login_time_frames() {
        let source = Snapshot {
            region: crate::login::Region::Jp,
            id: 1,
            frames: vec![
                Frame {
                    marker: 0,
                    packet_id: 11000,
                    packet_index: 0,
                    payload: WireMessage::default().encode(),
                },
                Frame {
                    marker: 0,
                    packet_id: 11002,
                    packet_index: 0,
                    payload: WireMessage::default().encode(),
                },
                Frame {
                    marker: 0,
                    packet_id: 11003,
                    packet_index: 0,
                    payload: vec![0x08, 0x01],
                },
            ],
            owned_ship_ids: BTreeSet::new(),
            ship_rename_info: Default::default(),
        };
        let request = Frame {
            marker: 0,
            packet_id: 11001,
            packet_index: 9,
            payload: vec![0x08, 0x01],
        };
        for doc in [
            PlayerDocument::default(),
            PlayerDocument {
                ship_locks: [(7, true)].into(),
                ..Default::default()
            },
        ] {
            let bytes = project(&source, 1, &request, &doc, 123456).unwrap();
            let mut reader = bytes.as_slice();
            for expected_id in [11000, 11002, 11003] {
                let frame = crate::protocol::read_frame(&mut reader).unwrap().unwrap();
                assert_eq!(frame.packet_id, expected_id);
                if matches!(expected_id, 11000 | 11002) {
                    assert_eq!(
                        WireMessage::parse(&frame.payload).unwrap().last_varint(1),
                        Some(123456)
                    );
                } else {
                    assert_eq!(frame.payload, [0x08, 0x01]);
                }
            }
        }
    }

    #[test]
    fn projects_regional_fixed_monday_reference_in_both_time_packets() {
        let request = Frame {
            marker: 0,
            packet_id: 11001,
            packet_index: 9,
            payload: vec![8, 1],
        };
        for (region, reference) in [
            (Region::Jp, 1_606_057_200u32),
            (Region::Kr, 1_606_057_200),
            (Region::Cn, 1_606_060_800),
            (Region::Tw, 1_606_060_800),
            (Region::En, 1_606_114_800),
        ] {
            let snapshot = Snapshot {
                region,
                id: 1,
                frames: vec![
                    Frame {
                        marker: 0,
                        packet_id: 11000,
                        packet_index: 0,
                        payload: WireMessage::default().encode(),
                    },
                    Frame {
                        marker: 0,
                        packet_id: 11002,
                        packet_index: 0,
                        payload: WireMessage::default().encode(),
                    },
                    Frame {
                        marker: 0,
                        packet_id: 11003,
                        packet_index: 0,
                        payload: vec![8, 1],
                    },
                ],
                owned_ship_ids: BTreeSet::new(),
                ship_rename_info: Default::default(),
            };
            for now in [1_700_000_000, 1_800_000_000] {
                let output =
                    project(&snapshot, 1, &request, &PlayerDocument::default(), now).unwrap();
                let mut input = output.as_slice();
                for id in [11000, 11002] {
                    let frame = crate::protocol::read_frame(&mut input).unwrap().unwrap();
                    assert_eq!(frame.packet_id, id);
                    let body = WireMessage::parse(&frame.payload).unwrap();
                    assert_eq!(body.last_varint(1), Some(u64::from(now)));
                    assert_eq!(body.last_varint(2), Some(u64::from(reference)));
                }
            }
        }
    }
}
