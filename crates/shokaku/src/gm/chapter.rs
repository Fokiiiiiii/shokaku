use crate::{
    gm::command as gm,
    network::router::{Ctx, Reply},
    player::document::PlayerDocument,
    proto::{Chapterinfo, Sc11101, Sc13001, Sc20002},
};
use prost::Message;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

fn number(row: &Value, key: &str) -> u32 {
    row.get(key)
        .and_then(Value::as_u64)
        .and_then(|value| u32::try_from(value).ok())
        .unwrap_or_default()
}

fn stage_id(stage: &str) -> Option<u32> {
    if let Some((map, stage)) = stage.split_once(['-', '–', '－']) {
        let map: u32 = map.parse().ok()?;
        let stage: u32 = stage.parse().ok()?;
        if !(1..100).contains(&stage) {
            return None;
        }
        return map.checked_mul(100)?.checked_add(stage);
    }
    stage.parse().ok()
}

pub(crate) fn clear(
    ctx: &Ctx<'_>,
    doc: &mut PlayerDocument,
    args: &str,
) -> Result<Reply<Sc11101>, &'static str> {
    let invalid = gm::localized(
        ctx,
        [
            "章を確認してください。例 /chapter clear 7-1",
            "Check the stage. Example: /chapter clear 7-1",
            "请检查关卡。示例 /chapter clear 7-1",
            "請檢查關卡。範例 /chapter clear 7-1",
            "스테이지를 확인하세요. 예: /chapter clear 7-1",
        ],
    );
    let unavailable = gm::unavailable(ctx);
    let data = ctx.gamedata.ok_or(unavailable)?;
    let templates = &data.chapter_templates;
    let mut stages = args.split_whitespace();
    let first = stages.next().ok_or(invalid)?;
    let rows = if first.eq_ignore_ascii_case("all") && stages.next().is_none() {
        templates.iter().collect::<Vec<_>>()
    } else {
        let start = stage_id(first)
            .filter(|id| templates.contains_key(id))
            .ok_or(invalid)?;
        let end = match stages.next() {
            Some(stage) => stage_id(stage)
                .filter(|id| *id >= start && templates.contains_key(id))
                .ok_or(invalid)?,
            None => start,
        };
        if stages.next().is_some() {
            return Err(invalid);
        }
        templates.range(start..=end).collect()
    };
    if rows.is_empty() {
        return Err(invalid);
    }
    let payload = ctx
        .snapshot
        .and_then(|snapshot| snapshot.payload(13001))
        .ok_or(unavailable)?;
    let payload = crate::chapter::campaign::progress::project_campaign_extras(
        payload.to_vec(),
        doc,
        ctx.clock.unix_seconds(),
    )
    .ok_or(unavailable)?;
    let mut message = Sc13001::decode(payload.as_slice()).map_err(|_| unavailable)?;
    let base: BTreeMap<_, _> = std::mem::take(&mut message.chapter_list)
        .into_iter()
        .map(|chapter| (chapter.id, chapter))
        .collect();
    let mut newly_cleared = BTreeSet::new();
    for (&id, row) in rows {
        let mut chapter = doc
            .chapter_progress
            .get(&id)
            .and_then(|bytes| Chapterinfo::decode(bytes.as_slice()).ok())
            .or_else(|| base.get(&id).cloned())
            .unwrap_or(Chapterinfo {
                id,
                ..Default::default()
            });
        if chapter.progress < 100 {
            newly_cleared.insert(id);
            chapter.today_defeat_count = chapter.today_defeat_count.saturating_add(1);
        }
        chapter.progress = 100;
        chapter.defeat_count = chapter.defeat_count.max(1);
        chapter.kill_boss_count = chapter.kill_boss_count.max(number(row, "num_1"));
        chapter.kill_enemy_count = chapter.kill_enemy_count.max(number(row, "num_2"));
        chapter.take_box_count = chapter.take_box_count.max(number(row, "num_3"));
        crate::chapter::rows::save(doc, id, chapter.encode_to_vec());
        message.chapter_list.push(chapter);
    }
    let label = gm::localized(ctx, ["クリア", "Cleared", "已通关", "已通關", "클리어"]);
    let mut reply = Reply::from(Sc11101 {
        result: 0,
        msg: Some(format!("{label} ★3: {}", message.chapter_list.len())),
    })
    .with_push(13001, &message);
    let info = crate::activity::tasks::record_chapter_clears(ctx, doc, &newly_cleared);
    if !info.is_empty() {
        reply = reply.with_push(20002, &Sc20002 { info });
    }
    Ok(reply)
}
