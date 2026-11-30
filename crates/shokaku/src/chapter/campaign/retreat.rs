use crate::{network::router::Ctx, player::document::PlayerDocument};
use prost::Message;
use shokaku_core::proto;

use super::{
    operations::{OpRequest, OpResponse},
    progress::chapter_is_hard,
    session::{BOSS, CurrentChapter, num, store_chapter},
};

pub(super) fn retreat(
    ctx: &Ctx<'_>,
    doc: &mut PlayerDocument,
    chapter: &mut CurrentChapter,
    request: &OpRequest,
    response: &mut OpResponse,
) -> Result<(), ()> {
    if request.group_id == 0 || chapter.main_group_list.len() <= 1 {
        if chapter
            .cell_list
            .iter()
            .any(|cell| cell.item_type == Some(BOSS) && cell.item_flag == Some(1))
        {
            record_clear(ctx, doc, chapter, request, response);
        }
        doc.chapter_session = None;
        doc.chapter_battle_update.clear();
    } else {
        if !chapter
            .main_group_list
            .iter()
            .any(|g| g.id == request.group_id)
        {
            return Err(());
        }
        chapter.main_group_list.retain(|g| g.id != request.group_id);
        store_chapter(doc, chapter);
    }
    Ok(())
}

fn record_clear(
    ctx: &Ctx<'_>,
    doc: &mut PlayerDocument,
    chapter: &CurrentChapter,
    request: &OpRequest,
    response: &mut OpResponse,
) {
    let mut progress = doc
        .chapter_progress
        .get(&chapter.id)
        .and_then(|bytes| proto::Chapterinfo::decode(bytes.as_slice()).ok())
        .or_else(|| {
            ctx.snapshot
                .and_then(|snapshot| proto::Sc13001::decode(snapshot.payload(13001)?).ok())
                .and_then(|campaign| {
                    campaign
                        .chapter_list
                        .into_iter()
                        .find(|entry| entry.id == chapter.id)
                })
        })
        .unwrap_or(proto::Chapterinfo {
            id: chapter.id,
            ..Default::default()
        });
    if progress.progress >= 100 {
        progress.pass_count = progress.pass_count.saturating_add(1);
    }
    let increment = ctx
        .gamedata
        .and_then(|data| data.chapter_templates.get(&chapter.id))
        .map_or(0, |row| num(row, "progress_boss", 0));
    progress.progress = progress.progress.saturating_add(increment).min(100);
    progress.kill_boss_count = progress.kill_boss_count.saturating_add(1);
    progress.kill_enemy_count = progress
        .kill_enemy_count
        .saturating_add(chapter.kill_count.saturating_sub(1));
    progress.defeat_count = progress.defeat_count.saturating_add(1);
    let now = ctx.clock.unix_seconds();
    let day = crate::meowfficer::economy::day(now, &doc.region);
    if doc.chapter_clear_days.insert(chapter.id, day) != Some(day) {
        progress.today_defeat_count = 0;
    }
    progress.today_defeat_count = progress.today_defeat_count.saturating_add(1);
    if let Some(data) = ctx.gamedata {
        if chapter_is_hard(data, chapter.id)
            && crate::meowfficer::economy::day(chapter.start_time, &doc.region) == day
        {
            let base = match doc.chapter_daily {
                Some((saved, count)) if saved == day => count,
                Some(_) => 0,
                None => ctx
                    .snapshot
                    .and_then(|s| proto::Sc13201::decode(s.payload(13201)?).ok())
                    .map_or(0, |p| p.elite_expedition_count),
            };
            let quota = data
                .gameset("elite_quota")
                .and_then(|row| u32::try_from(row.key_value).ok())
                .unwrap_or(3);
            doc.chapter_daily = Some((day, base.saturating_add(1).min(quota)));
        }
        if request.arg1 == Some(1) && data.chapter_auto_statistics.contains_key(&chapter.id) {
            let seconds = now.saturating_sub(chapter.start_time).max(1);
            let baseline = ctx
                .snapshot
                .and_then(|s| proto::Sc13001::decode(s.payload(13001)?).ok())
                .and_then(|p| {
                    p.chapter_auto_record_list
                        .into_iter()
                        .find(|r| r.r#type == 1 && r.id == chapter.id)
                })
                .map_or(
                    seconds,
                    |r| {
                        if r.seconds == 0 { seconds } else { r.seconds }
                    },
                );
            let record = doc
                .chapter_auto_records
                .entry(chapter.id)
                .or_insert(baseline);
            *record = (*record).min(seconds);
            response.auto_battle_time_update = Some(*record);
        }
        crate::chapter::remaster_award::record_clear(doc, data, 0, chapter.id, 1);
    }
    doc.chapter_progress
        .insert(chapter.id, progress.encode_to_vec());
}
