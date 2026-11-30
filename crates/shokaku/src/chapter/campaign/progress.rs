use crate::player::{document::PlayerDocument, gamedata::GameData};
use prost::Message;
use shokaku_core::proto;

use super::session::num;

pub(crate) fn project_campaign_extras(
    mut payload: Vec<u8>,
    doc: &crate::player::document::PlayerDocument,
    now: u32,
) -> Option<Vec<u8>> {
    if let Some(state) = &doc.remaster_tickets {
        payload = crate::chapter::remaster_tickets::project(&payload, state, now, &doc.region)?;
    }
    if let Some(state) = &doc.chapter_auto_time {
        payload = crate::chapter::auto_time::project(&payload, state, now, &doc.region)?;
    }
    if let Some(state) = &doc.chapter_auto_ops {
        payload = crate::chapter::auto::project(&payload, state, now, &doc.region)?;
    }
    if let Some(state) = &doc.chapter_auto_run {
        payload = crate::chapter::auto_run::project(&payload, state)?;
    }
    if let Some(state) = &doc.chapter_elite {
        payload = crate::chapter::elite::project(&payload, state)?;
    }
    if !doc.chapter_auto_records.is_empty() || !doc.chapter_clear_days.is_empty() {
        let mut packet = proto::Sc13001::decode(payload.as_slice()).ok()?;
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
        let day = crate::meowfficer::economy::day(now, &doc.region);
        for entry in &mut packet.chapter_list {
            if doc
                .chapter_clear_days
                .get(&entry.id)
                .is_some_and(|&saved| saved != day)
            {
                entry.today_defeat_count = 0;
            }
        }
        payload = packet.encode_to_vec();
    }
    Some(payload)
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
