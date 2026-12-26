mod activity;
mod bags;
mod base;
mod campaign;
mod collection;
mod commander;
mod fleet;
mod ships;
#[cfg(test)]
mod tests;

use super::{roster::Roster, snapshot::Snapshot};
use crate::{
    inventory::ledger::Inventory,
    player::{document::PlayerDocument, gamedata::GameData, rename::RenameRules},
    protocol::{Frame, encode_frame},
    ship::grant::GrantPlan,
};
use prost::Message;
use ships::DockPackets;
use shokaku_core::wire::WireMessage;

pub(crate) use bags::equipment;
pub(crate) use ships::project_shadow_skins;

struct Projection<'a> {
    snapshot: &'a Snapshot,
    doc: &'a PlayerDocument,
    now: u32,
    data: Option<&'a GameData>,
    inventory: Option<&'a Inventory>,
    gm_enabled: bool,
}

pub fn project(
    snapshot: &Snapshot,
    id: u32,
    frame: &Frame,
    doc: &PlayerDocument,
    now: u32,
) -> Option<Vec<u8>> {
    project_with_grant(snapshot, id, frame, doc, now, None)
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
    if let Some(ledger) = doc
        .inventory
        .as_ref()
        .filter(|l| l.current.is_none() && !l.deltas.is_empty())
    {
        let mut imported = doc.clone();
        imported.inventory = Some(crate::inventory::ledger::Ledger {
            current: Some(Inventory::starting(snapshot)?.effective(ledger)),
            ..Default::default()
        });
        return sync(snapshot, id, frame, &imported, now, grant, rules, data);
    }
    sync(snapshot, id, frame, doc, now, grant, rules, data)
}

#[allow(clippy::too_many_arguments)]
pub fn sync(
    snapshot: &Snapshot,
    id: u32,
    frame: &Frame,
    doc: &PlayerDocument,
    now: u32,
    grant: Option<&GrantPlan>,
    rules: &RenameRules,
    data: Option<&GameData>,
) -> Option<Vec<u8>> {
    if snapshot.id != id
        || frame.packet_id != 11001
        || frame.marker != 0
        || WireMessage::parse(&frame.payload)?.last_varint(1).is_none()
    {
        return None;
    }
    let roster = Roster::new(snapshot, grant, doc);
    let projection = Projection {
        snapshot,
        doc,
        now,
        data,
        inventory: doc.inventory.as_ref().and_then(|l| l.current.as_ref()),
        gm_enabled: snapshot.gm_enabled(),
    };
    let mut ships = DockPackets::assemble(snapshot, doc, &roster, grant, data)?;
    let mut output = Vec::new();
    for frame_type in snapshot.frames() {
        let id = frame_type.packet_id;
        if matches!(id, 12001 | 12010) {
            for (id, body) in ships.packets.pop_front()? {
                encode_login_frame(&mut output, id, frame.packet_index, &body)?;
            }
        } else {
            let body = projection.project_packet(
                frame_type,
                grant,
                ships.skins.as_deref(),
                &roster,
                rules,
            )?;
            let body = ships.count_packet(id, body)?;
            let body = doc
                .login_wire_forms
                .get(&id)
                .and_then(|form| form.restore(&body))
                .unwrap_or(body);
            encode_login_frame(&mut output, id, frame.packet_index, &body)?;
        }
    }
    Some(output)
}

impl Projection<'_> {
    fn project_packet(
        &self,
        original: &Frame,
        grant: Option<&GrantPlan>,
        grant_skins: Option<&[Vec<u8>]>,
        roster: &Roster<'_>,
        rules: &RenameRules,
    ) -> Option<Vec<u8>> {
        let packet_id = original.packet_id;
        let payload = match packet_id {
            20001
                if let Some(body) = self.doc.tasks.as_ref().and_then(|s| {
                    s.login_packet(self.doc, self.data, self.now, self.snapshot.region())
                }) =>
            {
                return Some(body);
            }
            11210 if self.doc.empty_permanent_list => {
                return self.doc.current_login_packet(packet_id, self.now);
            }
            11000 | 11002 if self.doc.clock_rows.is_some() => {
                return self.doc.clock_packet(packet_id, Some(self.now));
            }
            33114 if self.doc.profile_slots.is_some() => {
                return self.doc.current_login_packet(packet_id, self.now);
            }
            12101 if self.doc.formation_fields.is_some() && self.doc.fleet_groups.is_some() => {
                return self.doc.current_login_packet(packet_id, self.now);
            }
            22300 if self.doc.handbook_rows.is_some() => {
                return self.doc.handbook_packet(self.data);
            }
            22001 if self.doc.academy_rows.is_some() => return self.doc.academy_packet(self.now),
            11003 if self.doc.profile_slots.is_some() => {
                self.doc.profile_packet(Some(self.gm_enabled), false)?
            }
            30001 if self.doc.mail_counts.is_some() || self.doc.mailbox.is_some() => {
                return self.doc.current_login_packet(packet_id, self.now);
            }
            30101 if self.doc.compensation_counts.is_some() || self.doc.compensation.is_some() => {
                return self.doc.current_login_packet(packet_id, self.now);
            }
            50000 if self.doc.friend_social.is_some() => {
                let packet = self.doc.current_login_packet(packet_id, self.now)?;
                return if self.gm_enabled {
                    crate::gm::friend::project(&packet, self.snapshot.region())
                } else {
                    Some(packet)
                };
            }
            63000 | 63100 if self.doc.research_rows.is_some() => {
                return self.doc.current_login_packet(packet_id, self.now);
            }
            17001 if self.doc.collection_award_rows.is_some() && self.doc.trophies.is_some() => {
                return self
                    .doc
                    .collection_packet(self.data.map(|data| (roster, data)));
            }
            13001 if self.doc.chapter_owned_fields.is_some() => {
                return self.doc.campaign_packet(self.now);
            }
            12201 if self.doc.skin_order.is_some() => {
                return self.doc.skin_packet(grant_skins, self.now);
            }
            11210 if self.doc.activity_permanent.is_some() => {
                return self.doc.current_login_packet(packet_id, self.now);
            }
            28000 if self.doc.apartment_order.is_some() => {
                return self.doc.current_login_packet(packet_id, self.now);
            }
            11200 if self.doc.activity_order.is_some() => {
                self.doc.activity_packet_for(self.data.is_some())?
            }
            13002 if self.doc.commission_list.is_some() => {
                return self.doc.current_login_packet(packet_id, self.now);
            }
            12024 if self.doc.build_counters.is_some() => {
                return self.doc.current_login_packet(packet_id, self.now);
            }
            13000 if self.doc.chapter_session_current => {
                return self.doc.current_login_packet(packet_id, self.now);
            }
            13201 if self.doc.daily_rows.is_some() => {
                return self.doc.current_login_packet(packet_id, self.now);
            }
            16200 if self.doc.month_shop.as_ref().is_some_and(|s| s.current()) => {
                return self.doc.current_login_packet(packet_id, self.now);
            }
            64000 if self.doc.fleet_technology_order.is_some() => {
                return self.doc.current_login_packet(packet_id, self.now);
            }
            17001 if self.doc.collection_layout.is_some() => crate::ship::collection_rows::packet(
                self.doc.collection_layout.as_ref()?,
                &self.doc.collection_groups,
                self.doc.collection_award_rows.as_ref(),
                self.doc.trophies.as_ref(),
            )?,
            13001 if self.doc.chapter_layout.is_some() => Vec::new(),
            20201
                if self
                    .doc
                    .activity_task_progress
                    .as_ref()
                    .is_some_and(|p| p.imported()) =>
            {
                Vec::new()
            }
            14001 if self.doc.equipment_layout.is_some() => Vec::new(),
            14101 if self.doc.equipment_skin_order.is_some() => Vec::new(),
            15001 if self.doc.item_layout.is_some() => Vec::new(),
            20101 if self.doc.tasks.as_ref().is_some_and(|s| s.has_weekly()) => Vec::new(),
            19001 if self.doc.backyard.is_some() => Vec::new(),
            25001 if self.doc.meowfficer.is_some() || self.doc.cat_fields.is_some() => {
                return self.doc.current_login_packet(packet_id, self.now);
            }
            26120 if self.doc.game_room_push.is_some() => Vec::new(),
            _ => original.payload.clone(),
        };
        let payload = match packet_id {
            11000 | 11002 => self.server_time(payload),
            11003 => self.commander(payload, grant.map(|plan| plan.dock_capacity), rules),
            11200 => self.activities(payload),
            11213 => self.rerun_progress(payload),
            12024 => self.builds(payload),
            12031 => match self.doc.ship_energy_at {
                Some(energy_auto_increase_time) => Some(
                    crate::proto::Sc12031 {
                        energy_auto_increase_time,
                    }
                    .encode_to_vec(),
                ),
                None => Some(payload),
            },
            12101 => self.formation(payload),
            12201 => self.skins(payload, grant_skins),
            13000 => self.chapter_session(payload),
            13001 => self.chapter_progress(payload),
            13002 => self.commissions(payload),
            13201 => self.daily_chapters(payload),
            14001 => self.equipment_bag(payload),
            14101 => self.equipment_skins(payload),
            15001 => self.item_bag(payload),
            16200 => self.month_shop(payload),
            17001 => self.collection(payload, roster),
            19001 => self.backyard(payload),
            20001 => self.tasks(payload, original),
            20101 => self.weekly_tasks(payload),
            20201 => self.activity_tasks(payload),
            20202..=20204 => self.activity_task_delta(payload),
            22001 => self.academy(payload),
            22300 => self.handbook(payload),
            25001 => self.meowfficers(payload),
            26120 => self.game_room(payload),
            28000 => self.dorm3d(payload),
            33114 => self.world(),
            50000 => self.friends(payload),
            63000 => self.technology_research(payload),
            63100 => self.blueprints(payload),
            64000 => self.fleet_technology(payload),
            _ => Some(payload),
        }?;
        if matches!(packet_id, 11003 | 12201 | 14001 | 22001)
            && let Some(shop) = &self.doc.normal_shop
        {
            crate::shop::normal::project(&payload, packet_id, shop, &self.doc.region, self.now)
        } else {
            Some(payload)
        }
    }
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
