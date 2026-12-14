use crate::player::{document::PlayerDocument, gamedata::GameData};
use prost::Message;
use shokaku_core::proto;

use super::session::num;

pub(crate) fn project_campaign_extras(
    payload: Vec<u8>,
    doc: &PlayerDocument,
    now: u32,
) -> Option<Vec<u8>> {
    if doc.remaster_tickets.is_none()
        && doc.chapter_auto_time.is_none()
        && doc.chapter_auto_ops.is_none()
        && doc.chapter_auto_run.is_none()
        && doc.chapter_elite.is_none()
        && !doc
            .chapter_records_changed
            .unwrap_or(!doc.chapter_auto_records.is_empty())
        && doc.chapter_clear_days.is_empty()
    {
        return Some(payload);
    }
    let mut packet = proto::Sc13001::decode(payload.as_slice()).ok()?;
    apply_fields(&mut packet, doc, now)?;
    Some(packet.encode_to_vec())
}
pub(crate) fn apply_fields(
    packet: &mut proto::Sc13001,
    doc: &PlayerDocument,
    now: u32,
) -> Option<()> {
    if let Some(state) = &doc.remaster_tickets {
        crate::chapter::remaster_tickets::apply(packet, state, now, &doc.region)?;
    }
    if let Some(state) = &doc.chapter_auto_time {
        crate::chapter::auto_time::apply(packet, state, now, &doc.region)?;
    }
    if let Some(state) = &doc.chapter_auto_ops {
        crate::chapter::auto::apply(packet, state, now, &doc.region)?;
    }
    if let Some(state) = &doc.chapter_auto_run {
        crate::chapter::auto_run::apply(packet, state)?;
    }
    if let Some(state) = &doc.chapter_elite {
        crate::chapter::elite::apply(packet, state)?;
    }
    if doc.chapter_records_changed.is_none() && !doc.chapter_auto_records.is_empty() {
        packet
            .chapter_auto_record_list
            .retain(|entry| entry.r#type != 1 || !doc.chapter_auto_records.contains_key(&entry.id));
        packet
            .chapter_auto_record_list
            .extend(doc.chapter_auto_records.iter().map(|(&id, &seconds)| {
                proto::ChapterAutoRecord {
                    r#type: 1,
                    id,
                    seconds,
                }
            }));
    }
    if !doc.chapter_clear_days.is_empty() {
        let day = crate::meowfficer::economy::day(now, &doc.region);
        for entry in &mut packet.chapter_list {
            if doc
                .chapter_clear_days
                .get(&entry.id)
                .is_some_and(|saved| *saved != day)
            {
                entry.today_defeat_count = 0;
            }
        }
    }
    Some(())
}

pub(crate) fn project_hard_daily(
    payload: &[u8],
    doc: &PlayerDocument,
    now: u32,
) -> Option<Vec<u8>> {
    let mut packet = proto::Sc13201::decode(payload).ok()?;
    let day = crate::meowfficer::economy::day(now, &doc.region);
    if let Some((saved, count)) = doc.chapter_daily {
        packet.elite_expedition_count = if saved == day { count } else { 0 };
    }
    packet
        .chapter_count_list
        .retain(|entry| !doc.chapter_clear_days.contains_key(&entry.id));
    packet
        .chapter_count_list
        .extend(doc.chapter_clear_days.iter().filter_map(|(&id, &saved)| {
            if saved != day {
                return None;
            }
            let progress =
                proto::Chapterinfo::decode(doc.chapter_progress.get(&id)?.as_slice()).ok()?;
            Some(proto::ExpeditionDailyCount {
                id,
                count: progress.today_defeat_count,
            })
        }));
    Some(packet.encode_to_vec())
}

pub(super) fn chapter_is_hard(data: &GameData, id: u32) -> bool {
    data.chapter_templates
        .get(&id)
        .and_then(|row| data.world_config("expedition_data_by_map", num(row, "map", 0)))
        .is_some_and(|row| num(row, "type", 0) == 2)
}
