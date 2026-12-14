use crate::{
    player::document::PlayerDocument,
    proto::{ExpeditionDailyCount, Sc13201},
    wire::{WireField, WireMessage, WireValue},
};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Serialize, Deserialize)]
pub struct DailyRows {
    escort: u32,
    quick_order: Vec<u32>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    extra: std::collections::BTreeMap<usize, u32>,
    stage_order: Vec<u32>,
    chapters: Vec<(u32, u32)>,
}

pub(crate) fn import(doc: &mut PlayerDocument, bytes: &[u8]) -> Option<()> {
    let packet = Sc13201::decode(bytes).ok()?;
    if packet.encode_to_vec() != bytes {
        return None;
    }
    let mut battle = doc.battle_packets.clone().unwrap_or_default();
    let mut seen = BTreeSet::new();
    let mut quick_order = Vec::new();
    let mut extra = std::collections::BTreeMap::new();
    for row in packet.count_list {
        if !battle.quick_periods.contains_key(&row.id) {
            if seen.insert(row.id) && row.count <= 100 && battle.quick_counts.len() < 10_000 {
                battle.quick_counts.insert(row.id, row.count);
            } else {
                extra.insert(quick_order.len(), row.count);
            }
            quick_order.push(row.id);
        }
    }
    let mut chapters = Vec::new();
    for row in packet.chapter_count_list {
        if !doc.chapter_clear_days.contains_key(&row.id) {
            chapters.push((row.id, row.count));
        }
    }
    let stage_order = packet.quick_expedition_list;
    if !battle.valid() {
        return None;
    }
    doc.daily_rows = Some(DailyRows {
        escort: packet.escort_expedition_count,
        quick_order,
        extra,
        stage_order,
        chapters,
    });
    doc.chapter_daily
        .get_or_insert((super::rows::UNDATED_REPAIRS, packet.elite_expedition_count));
    doc.battle_packets = Some(battle);
    Some(())
}

impl DailyRows {
    pub(crate) fn unlocked(&self, id: u32) -> bool {
        self.stage_order.contains(&id)
    }
    pub(crate) fn first_count(&self, id: u32) -> Option<u32> {
        self.quick_order
            .iter()
            .position(|n| *n == id)
            .and_then(|i| self.extra.get(&i).copied())
    }
    pub(crate) fn release_counts(&mut self, battle: &super::battle_packets::BattlePacketState) {
        self.extra.retain(|i, _| {
            self.quick_order
                .get(*i)
                .is_some_and(|id| !battle.quick_periods.contains_key(id))
        });
    }
    pub(crate) fn clear_chapter(&mut self, id: u32) {
        self.chapters.retain(|(key, _)| *key != id);
    }
    pub(crate) fn packet(&self, doc: &PlayerDocument, now: u32) -> Option<Vec<u8>> {
        let battle = doc.battle_packets.as_ref()?;
        let day = crate::meowfficer::economy::day(now, &doc.region);
        let (saved, count) = doc.chapter_daily?;
        let quick = |id: u32| ExpeditionDailyCount {
            id,
            count: battle.quick_counts.get(&id).copied().unwrap_or(0),
        };
        let mut packet = Sc13201 {
            count_list: self
                .quick_order
                .iter()
                .enumerate()
                .filter(|(_, id)| !battle.quick_periods.contains_key(id))
                .map(|(i, &id)| {
                    self.extra
                        .get(&i)
                        .map_or_else(|| quick(id), |&count| ExpeditionDailyCount { id, count })
                })
                .collect(),
            elite_expedition_count: if saved == day || saved == super::rows::UNDATED_REPAIRS {
                count
            } else {
                0
            },
            escort_expedition_count: self.escort,
            chapter_count_list: self
                .chapters
                .iter()
                .filter(|(id, _)| !doc.chapter_clear_days.contains_key(id))
                .map(|&(id, count)| ExpeditionDailyCount { id, count })
                .collect(),
            quick_expedition_list: self.stage_order.clone(),
        };
        let progress = &doc.chapter_progress;
        packet
            .chapter_count_list
            .extend(doc.chapter_clear_days.iter().filter_map(|(&id, &saved)| {
                (saved == day).then_some(())?;
                let chapter =
                    crate::proto::Chapterinfo::decode(progress.get(&id)?.as_slice()).ok()?;
                Some(ExpeditionDailyCount {
                    id,
                    count: chapter.today_defeat_count,
                })
            }));
        let mut bytes = packet.encode_to_vec();
        let changed = battle.quick_periods.iter().map(|(&id, &until)| {
            let mut row = quick(id);
            if now >= until {
                row.count = 0;
            }
            WireField {
                tag: 1,
                value: WireValue::LengthDelimited(row.encode_to_vec()),
            }
        });
        let known: BTreeSet<_> = self.stage_order.iter().copied().collect();
        let stages = battle.quick_stages.difference(&known).map(|&id| WireField {
            tag: 5,
            value: WireValue::Varint(id.into()),
        });
        bytes.extend(
            WireMessage {
                fields: changed.chain(stages).collect(),
            }
            .encode(),
        );
        if saved != super::rows::UNDATED_REPAIRS || !doc.chapter_clear_days.is_empty() {
            bytes = Sc13201::decode(bytes.as_slice()).ok()?.encode_to_vec();
        }
        Some(bytes)
    }
}
