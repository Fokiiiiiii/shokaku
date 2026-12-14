use crate::{
    player::{document::PlayerDocument, gamedata::GameData},
    proto::{Sc20001, Sc22300, Tuthandbook},
};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Serialize, Deserialize)]
pub struct HandbookRows {
    order: Vec<u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    repeats: BTreeMap<usize, Page>,
    pages: BTreeMap<u32, Page>,
    finished: Vec<u32>,
}
#[derive(Clone, Serialize, Deserialize)]
struct Page {
    values: Option<(u32, u32)>,
    finished: Vec<u32>,
}

impl PlayerDocument {
    pub(crate) fn import_handbook(&mut self, bytes: &[u8]) -> Option<()> {
        let p = Sc22300::decode(bytes).ok()?;
        if p.encode_to_vec() != bytes {
            return None;
        }
        let mut order = Vec::new();
        let mut pages = BTreeMap::new();
        let mut repeats = BTreeMap::new();
        for page in p.handbooks {
            let id = page.id;
            let row = Page {
                values: Some((page.pt, page.award)),
                finished: page.finished_task_ids,
            };
            if let std::collections::btree_map::Entry::Vacant(e) = pages.entry(id) {
                e.insert(row);
            } else {
                repeats.insert(order.len(), row);
            }
            order.push(id);
        }
        self.handbook_rows = Some(HandbookRows {
            order,
            repeats,
            pages,
            finished: p.finished_task_ids,
        });
        self.take_handbook_fields();
        Some(())
    }
    pub(crate) fn take_handbook_fields(&mut self) {
        let (Some(rows), Some(h)) = (&mut self.handbook_rows, &mut self.handbook) else {
            return;
        };
        for (id, current) in &mut h.pages {
            if let Some(row) = rows.pages.get_mut(id)
                && let Some((_, award)) = row.values.take()
            {
                current.award = current.award.max(award);
                current.finished_task_ids.extend(&row.finished);
            }
        }
    }
    pub(crate) fn handbook_packet(&self, data: Option<&GameData>) -> Option<Vec<u8>> {
        let rows = self.handbook_rows.as_ref()?;
        let mut order = rows.order.clone();
        let mut finished = rows.finished.clone();
        let mut pages = rows
            .pages
            .iter()
            .map(|(&id, row)| {
                let (pt, award) = row.values.unwrap_or_default();
                (
                    id,
                    Tuthandbook {
                        id,
                        pt,
                        award,
                        finished_task_ids: row.finished.clone(),
                    },
                )
            })
            .collect::<BTreeMap<_, _>>();
        if let Some(manual) = &self.commander_manual {
            for (&id, state) in &manual.pages {
                let page = pages.entry(id).or_insert_with(|| {
                    order.push(id);
                    Tuthandbook {
                        id,
                        ..Default::default()
                    }
                });
                page.award = page.award.max(state.award);
                for &task in state.task_ids.iter().filter(|id| {
                    self.tasks
                        .as_ref()
                        .is_some_and(|s| s.is_finished(**id, &Sc20001::default()))
                }) {
                    if !page.finished_task_ids.contains(&task) {
                        page.finished_task_ids.push(task);
                        if !finished.contains(&task) {
                            page.pt = page.pt.saturating_add(1);
                        }
                    }
                    if !finished.contains(&task) {
                        finished.push(task);
                    }
                }
            }
        }
        let repeated = |id: u32, row: &Page| {
            let (pt, award) = row.values.unwrap_or_default();
            Tuthandbook {
                id,
                pt,
                award,
                finished_task_ids: row.finished.clone(),
            }
        };
        if self.handbook.is_some() || data.is_some() {
            for (&pos, row) in &rows.repeats {
                let id = *order.get(pos)?;
                pages.insert(id, repeated(id, row));
            }
        }
        if let Some(state) = &self.handbook {
            for &id in super::tactical_lessons::HANDBOOK_PAGES {
                pages.entry(id).or_insert_with(|| Tuthandbook {
                    id,
                    ..Default::default()
                });
            }
            for (&id, current) in &state.pages {
                let page = pages.entry(id).or_insert_with(|| Tuthandbook {
                    id,
                    ..Default::default()
                });
                page.award = page.award.max(current.award);
                page.pt = current.pt;
                for &task in &current.finished_task_ids {
                    if !page.finished_task_ids.contains(&task) {
                        page.finished_task_ids.push(task);
                    }
                }
            }
            finished.extend(&state.finished_task_ids);
        }
        let pages = if self.handbook.is_some() || data.is_some() {
            finished.sort_unstable();
            finished.dedup();
            for (&id, page) in &mut pages {
                if let Some(cfg) = data.and_then(|d| d.world_config("tutorial_handbook_task", id)) {
                    let done: BTreeSet<_> = page
                        .finished_task_ids
                        .iter()
                        .chain(&finished)
                        .copied()
                        .collect();
                    page.pt = super::tactical_lessons::handbook_points(cfg, &done);
                }
            }
            pages.into_values().collect()
        } else {
            order
                .into_iter()
                .enumerate()
                .filter_map(|(pos, id)| {
                    rows.repeats
                        .get(&pos)
                        .map(|r| repeated(id, r))
                        .or_else(|| pages.remove(&id))
                })
                .collect()
        };
        Some(
            Sc22300 {
                handbooks: pages,
                finished_task_ids: finished,
            }
            .encode_to_vec(),
        )
    }
}
