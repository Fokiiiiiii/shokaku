use super::Projection;
use crate::{inventory::ledger as inventory, player::rename::RenameRules};
use prost::Message;
use shokaku_core::wire::{WireField, WireMessage, WireValue};

impl Projection<'_> {
    pub(super) fn commander(
        &self,
        mut payload: Vec<u8>,
        dock_capacity: Option<u32>,
        rules: &RenameRules,
    ) -> Option<Vec<u8>> {
        let doc = self.doc;
        let now = self.now;
        let snapshot = self.snapshot;
        if let Some(level) = doc.mail_storage_level
            && WireMessage::parse(&payload)?.last_varint(48) != Some(level.into())
        {
            let mut player = crate::proto::Sc11003::decode(payload.as_slice()).ok()?;
            player.mail_storeroom_lv = level;
            payload = player.encode_to_vec();
        }
        if let Some(capacity) = dock_capacity {
            let mut message = WireMessage::parse(&payload)?;
            message.set_varint(
                10,
                u64::from(capacity.saturating_add(doc.grant_dock_increase.unwrap_or(0))),
            );
            payload = message.encode();
        }
        if let Some(capacity) = doc.bag_capacity(snapshot) {
            let mut message = WireMessage::parse(&payload)?;
            if message.last_varint(11) != Some(u64::from(capacity)) {
                message.set_varint(11, u64::from(capacity));
                payload = message.encode();
            }
        }
        if let Some(dorm3d) = &doc.dorm3d {
            payload = crate::dorm3d::overview::project_livingarea_cover(&payload, dorm3d)?;
        }
        if let Some(social) = &doc.ship_social {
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
        if let Some(attire) = &doc.attire {
            payload = crate::player::attire_packets::project(&payload, attire)?;
        }
        if (doc.commander_stats.is_none() || doc.profile_slots.is_none())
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
        if let Some(charge) = &doc.charge_state
            && (charge.month_left_date != 0
                || !charge.combat_ui.is_empty()
                || !charge.icon_frames.is_empty()
                || !charge.cg_skins.is_empty())
        {
            payload = crate::shop::charge::project_profile(&payload, charge, now)?;
        }
        payload = self.profile_progress(payload)?;
        payload = self.commander_overrides(payload, rules)?;
        if doc.profile_slots.is_some() {
            doc.append_sounds(&mut payload);
        } else if !doc.cryptolalia_unlocked.is_empty() {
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
        }
        Some(payload)
    }

    fn profile_progress(&self, mut payload: Vec<u8>) -> Option<Vec<u8>> {
        let doc = self.doc;
        let now = self.now;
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
        if (doc.commander_stats.is_none() || doc.profile_slots.is_none())
            && let Some(level) = doc.gm.as_ref().and_then(|gm| gm.commander_level)
        {
            payload = crate::gm::command::project_level(&payload, level, 0)?;
        }
        if (doc.commander_stats.is_none() || doc.profile_slots.is_none())
            && let Some(progress) = &doc.exercise_npc
        {
            payload = crate::operations::exercise_npc::project(&payload, progress)?;
        }
        if let Some(progress) = &doc.main_tutorial {
            payload = crate::player::profile_routes::project(&payload, progress)?;
        }
        doc.append_stories(&mut payload, true);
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
        if doc.profile_slots.is_some()
            && let Some(t) = &doc.tutorial
        {
            let mut m = WireMessage::parse(&payload)?;
            if let Some(id) = t.guide {
                m.set_varint(17, id.into());
            }
            if let Some(id) = t.new_guide {
                m.set_varint(52, id.into());
            }
            payload = m.encode();
            doc.append_stories(&mut payload, false);
        } else if let Some(tutorial) = &doc.tutorial {
            payload = crate::player::tutorial::project(&payload, tutorial)?;
        }
        if let Some(until) = doc.guild_wait_until {
            let mut message = WireMessage::parse(&payload)?;
            message.set_varint(26, u64::from(if until > now { until } else { 0 }));
            payload = message.encode();
        }
        if !doc.has_gallery_rows()
            && let Some(state) = &doc.appreciation
        {
            payload = crate::player::appreciation::project(&payload, state)?;
        }
        doc.append_manga(&mut payload);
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
        Some(payload)
    }

    fn commander_overrides(&self, mut payload: Vec<u8>, rules: &RenameRules) -> Option<Vec<u8>> {
        let doc = self.doc;
        let now = self.now;
        let data = self.data;
        let inventory = &self.inventory;
        if doc.profile_slots.is_some() {
            doc.append_resources(&mut payload)?;
        } else if let Some(inv) = inventory {
            payload = inventory::project_resources(&payload, inv)?;
        }
        if let Some(state) = &doc.gm_event {
            payload = crate::gm::event::project_shop_currency(&payload, state, now)?;
        }
        if doc.profile_slots.is_some()
            && let Some((level, xp)) = doc.commander_level_exp(data)
        {
            let mut m = WireMessage::parse(&payload)?;
            m.set_varint(3, level.into());
            m.set_varint(4, xp.into());
            payload = m.encode();
        } else if let Some(battle) = &doc.battle_packets {
            payload =
                battle
                    .cooperative_progress
                    .project(&payload, data, battle.world_player_exp)?;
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
        Some(payload)
    }

    pub(super) fn server_time(&self, mut payload: Vec<u8>) -> Option<Vec<u8>> {
        let now = self.now;
        let snapshot = self.snapshot;
        let mut message = WireMessage::parse(&payload)?;
        message.set_varint(1, u64::from(now));
        message.set_varint(
            2,
            u64::from(super::super::monday_reference(snapshot.region)),
        );
        payload = message.encode();
        Some(payload)
    }
}
