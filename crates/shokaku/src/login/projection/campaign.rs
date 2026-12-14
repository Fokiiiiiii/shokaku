use super::Projection;
use prost::Message;
use shokaku_core::wire::{WireField, WireMessage, WireValue};

impl Projection<'_> {
    pub(super) fn world(&self) -> Option<Vec<u8>> {
        let doc = self.doc;
        let snapshot = self.snapshot;
        let id = snapshot.id;
        let level = doc
            .gm
            .as_ref()
            .and_then(|gm| gm.commander_level)
            .or_else(|| {
                snapshot
                    .authenticated_profile(id)
                    .map(|profile| profile.level)
            })?;
        Some(crate::world::state::login_state(level, doc.world.as_ref()).encode_to_vec())
    }

    pub(super) fn chapter_session(&self, mut payload: Vec<u8>) -> Option<Vec<u8>> {
        let doc = self.doc;
        let now = self.now;
        if doc.chapter_session.is_some() || doc.chapter_repairs.is_some() {
            let mut message = WireMessage::parse(&payload)?;
            if let Some(chapter) = &doc.chapter_session {
                message.set_length_delimited(2, chapter.clone());
            }
            if doc.chapter_repairs.is_some() {
                message.set_varint(
                    1,
                    u64::from(crate::chapter::campaign::fleet_supply::repair_count(
                        doc, now, None,
                    )),
                );
            }
            payload = message.encode();
        }
        Some(payload)
    }

    pub(super) fn chapter_progress(&self, mut payload: Vec<u8>) -> Option<Vec<u8>> {
        let doc = self.doc;
        let now = self.now;
        if let Some(layout) = &doc.chapter_layout {
            payload = crate::chapter::rows::packet(
                layout,
                &doc.chapter_progress,
                doc.chapter_records_changed
                    .map(|_| &doc.chapter_auto_records),
            )?;
        } else if !doc.chapter_progress.is_empty() {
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
        payload = crate::chapter::campaign::progress::project_campaign_extras(payload, doc, now)?;
        Some(payload)
    }

    pub(super) fn commissions(&self, mut payload: Vec<u8>) -> Option<Vec<u8>> {
        let doc = self.doc;
        if !doc.commission_cancellations.is_empty()
            || !doc.commission_starts.is_empty()
            || !doc.commission_finished.is_empty()
            || !doc.commission_offers.is_empty()
            || !doc.commission_runs.is_empty()
            || doc.commission_daily.is_some()
        {
            payload = crate::operations::commission_run::projected_events(&payload, doc)?;
        }
        Some(payload)
    }

    pub(super) fn daily_chapters(&self, mut payload: Vec<u8>) -> Option<Vec<u8>> {
        let doc = self.doc;
        let now = self.now;
        if let Some(battle) = &doc.battle_packets {
            payload = crate::chapter::battle_packets::project_daily(&payload, battle, now)?;
        }
        if doc.chapter_daily.is_some() || !doc.chapter_clear_days.is_empty() {
            payload = crate::chapter::campaign::progress::project_hard_daily(&payload, doc, now)?;
        }
        Some(payload)
    }
}
