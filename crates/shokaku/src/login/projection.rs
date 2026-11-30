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
use ships::ShipLists;
use shokaku_core::wire::WireMessage;

pub(crate) use bags::equipment;

struct Projection<'a> {
    snapshot: &'a Snapshot,
    doc: &'a PlayerDocument,
    now: u32,
    data: Option<&'a GameData>,
    inventory: Option<Inventory>,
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
    if snapshot.id != id
        || frame.packet_id != 11001
        || frame.marker != 0
        || WireMessage::parse(&frame.payload)?.last_varint(1).is_none()
    {
        return None;
    }
    let roster = Roster::new(snapshot, grant, doc).with_ship_index();
    let projection = Projection {
        snapshot,
        doc,
        now,
        data,
        inventory: bags::login_inventory(snapshot, doc)?,
        gm_enabled: snapshot.gm_enabled(),
    };
    let gm_ship_frames = crate::gm::command::ship_frames(doc, &roster)?;
    let mut ships = ShipLists::new(doc, &roster, grant, !gm_ship_frames.is_empty())?;
    let mut output = Vec::new();
    let frames = snapshot.frames.iter().flat_map(|original| {
        std::iter::once((original, false)).chain(
            gm_ship_frames
                .iter()
                .filter(move |_| original.packet_id == 12001)
                .map(|frame| (frame, true)),
        )
    });
    for (original, gm_ship_frame) in frames {
        let packet_id = original.packet_id;
        if !gm_ship_frame && ships.has_grant() {
            match packet_id {
                12001 => {
                    ships.encode_grant(&mut output, frame.packet_index, doc, &roster, data)?;
                    continue;
                }
                12010 => continue,
                _ => {}
            }
        }
        let payload = if matches!(packet_id, 12001 | 12010) {
            ships.project_snapshot(original.payload.clone(), packet_id, doc, &roster, data)?
        } else {
            projection.project_packet(original, grant, &ships, &roster, rules)?
        };
        let payload = ships.project_count(payload, packet_id, &roster)?;
        encode_login_frame(&mut output, packet_id, frame.packet_index, &payload)?;
    }
    ships.finish_counts(&mut output)?;
    Some(output)
}

impl Projection<'_> {
    fn project_packet(
        &self,
        original: &Frame,
        grant: Option<&GrantPlan>,
        ships: &ShipLists,
        roster: &Roster<'_>,
        rules: &RenameRules,
    ) -> Option<Vec<u8>> {
        let packet_id = original.packet_id;
        let payload = original.payload.clone();
        let payload = match packet_id {
            11000 | 11002 => self.server_time(payload),
            11003 => self.commander(payload, grant.map(|plan| plan.dock_capacity), rules),
            11200 => self.activities(payload),
            11210 => self.permanent_progress(payload),
            11213 => self.rerun_progress(payload),
            12024 => self.builds(payload),
            12101 => self.formation(payload),
            12201 => self.skins(payload, ships.grant_skins()),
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
            30001 => self.mail_count(payload),
            30101 => self.compensation(payload),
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
