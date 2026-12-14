use super::{Region, snapshot::Snapshot};
use crate::{player::database, protocol::encode_frame};
use redb::{
    ReadableDatabase, ReadableTable, ReadableTableMetadata, TableDefinition, TableHandle,
    WriteTransaction,
};
use serde::{Deserialize, Serialize};
use std::{io, path::Path};

mod commander;
const ORDER: TableDefinition<&str, &[u8]> = TableDefinition::new("login_order");

#[derive(Serialize, Deserialize)]
struct Packet {
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    current: bool,
    id: u16,
    index: u16,
    fields: Vec<(String, String)>,
}

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid stored login")
}

pub(crate) fn seed_document(
    doc: &mut crate::player::document::PlayerDocument,
    snapshot: &Snapshot,
) {
    seed_domains(doc, snapshot);
    let Ok(fields) = database::fields(doc) else {
        return;
    };
    let mut repairs = std::collections::BTreeMap::new();
    for original in snapshot
        .frames()
        .filter(|f| !has_owner(f.packet_id, &fields))
    {
        use crate::proto::*;
        use prost::Message;
        macro_rules! normal {
            ($ty:ty) => {
                <$ty>::decode(original.payload.as_slice())
                    .ok()
                    .map(|p| p.encode_to_vec())
            };
        }
        let bytes = match original.packet_id {
            11003 => normal!(Sc11003),
            11200 => normal!(Sc11200),
            11210 => normal!(Sc11210),
            12024 => normal!(Sc12024),
            12201 => normal!(Sc12201),
            13000 => normal!(Sc13000),
            13001 => normal!(Sc13001),
            13002 => normal!(Sc13002),
            13201 => normal!(Sc13201),
            14001 => normal!(Sc14001),
            14101 => normal!(Sc14101),
            15001 => normal!(Sc15001),
            16200 => normal!(Sc16200),
            17001 => normal!(Sc17001),
            20101 => normal!(Sc20101),
            22001 => normal!(Sc22001),
            22300 => normal!(Sc22300),
            25001 => normal!(Sc25001),
            28000 => normal!(Sc28000),
            63000 => normal!(Sc63000),
            63100 => normal!(Sc63100),
            64000 => normal!(Sc64000),
            _ => None,
        };
        if let Some(bytes) = bytes
            && bytes != original.payload
        {
            repairs.insert(original.packet_id, bytes);
        }
    }
    if repairs.is_empty() {
        return;
    }
    let normalized = Snapshot {
        frames: snapshot
            .frames
            .iter()
            .map(|f| crate::protocol::Frame {
                marker: f.marker,
                packet_id: f.packet_id,
                packet_index: f.packet_index,
                payload: repairs.get(&f.packet_id).unwrap_or(&f.payload).clone(),
            })
            .collect(),
        region: snapshot.region,
        id: snapshot.id,
        owned_ship_ids: snapshot.owned_ship_ids.clone(),
        ship_rename_info: snapshot.ship_rename_info.clone(),
        ship_index: Default::default(),
        inventory: Default::default(),
    };
    seed_domains(doc, &normalized);
    let Ok(fields) = database::fields(doc) else {
        return;
    };
    for (id, bytes) in repairs
        .into_iter()
        .filter(|(id, _)| has_owner(*id, &fields))
    {
        if let Some(raw) = snapshot.payload(id) {
            doc.login_wire_forms
                .insert(id, super::wire_form::Form::new(raw, &bytes));
        }
    }
}

fn seed_domains(doc: &mut crate::player::document::PlayerDocument, snapshot: &Snapshot) {
    upgrade_domains(doc, snapshot);
    if !doc.tasks.as_ref().is_some_and(|t| t.imported())
        && let Some(tasks) = snapshot
            .payload(20001)
            .and_then(|p| crate::activity::tasks::TaskState::import(doc.tasks.as_ref(), p))
    {
        doc.tasks = Some(tasks);
    }
    if !doc.tasks.as_ref().is_some_and(|t| t.has_weekly())
        && let Some(payload) = snapshot.payload(20101)
    {
        let mut tasks = doc.tasks.clone().unwrap_or_default();
        if tasks.import_weekly(payload).is_some() {
            doc.tasks = Some(tasks);
        }
    }
    if doc.collection_layout.is_none()
        && let Some(payload) = snapshot.payload(17001)
    {
        crate::ship::collection_rows::import(doc, payload);
    }
    if doc.ship_layout.is_none() {
        crate::ship::rows::import(doc, snapshot);
    }
    if doc.equipment_layout.is_none() {
        crate::equipment::bag::import(doc, snapshot);
    }
    if doc.equipment_layout.as_ref().is_some_and(|l| !l.weapons) {
        crate::equipment::bag::import_weapons(doc);
    }
    if (doc.item_layout.is_none() || !doc.inventory.as_ref().is_some_and(|s| s.current.is_some()))
        && let Some(items) = snapshot.payload(15001)
        && let Some(base) = crate::inventory::ledger::Inventory::starting(snapshot)
    {
        let current = doc
            .inventory
            .as_ref()
            .map_or_else(|| base.clone(), |ledger| base.effective(ledger));
        doc.item_layout = crate::inventory::item_rows::import(items);
        if let Some(t) = doc
            .clock_rows
            .as_ref()
            .map(|c| c.captured_month(&doc.region))
        {
            doc.import_item_limits(t);
        }
        doc.inventory = Some(crate::inventory::ledger::Ledger {
            current: Some(current),
            ..Default::default()
        });
    }
    if doc.meowfficer.is_none()
        && let Some(payload) = snapshot.payload(25001)
        && let Ok(packet) = <crate::proto::Sc25001 as prost::Message>::decode(payload)
    {
        let mut cats = crate::meowfficer::build::initial_state(packet);
        if crate::meowfficer::overview::validate(&cats) {
            let canonical =
                prost::Message::encode_to_vec(&crate::meowfficer::overview::login_packet(&cats));
            if canonical != payload {
                doc.login_wire_forms
                    .insert(25001, super::wire_form::Form::new(payload, &canonical));
            }
            crate::meowfficer::home::home(&mut cats);
            doc.meowfficer = Some(cats);
        }
    }
    if doc.meowfficer.is_none()
        && doc.cat_fields.is_none()
        && let Some(raw) = snapshot.payload(25001)
        && let Some(shape) = super::field_order::capture(raw, &[3])
    {
        doc.cat_usage = crate::wire::WireMessage::parse(raw)
            .and_then(|m| m.last_varint(3))
            .and_then(|n| n.try_into().ok());
        doc.cat_fields = Some(shape);
    }
    if doc.equipment_skin_order.is_none()
        && let Some(payload) = snapshot.payload(14101)
    {
        crate::inventory::equipment_skins::import(doc, payload);
    }
    if doc.chapter_layout.is_none()
        && let Some(payload) = snapshot.payload(13001)
    {
        crate::chapter::rows::import(doc, payload);
    }
    if doc.fleet_groups.is_none() {
        doc.fleet_groups = snapshot.fleet_groups();
    }
    if doc.backyard.is_none()
        && let Some(payload) = snapshot.payload(19001)
    {
        let dorm = crate::backyard::dorm_state::BackyardState {
            snapshot: payload.to_vec(),
            ..Default::default()
        };
        if dorm.valid() {
            doc.backyard = Some(dorm);
        }
    }
    if doc.game_room_push.is_none()
        && let Some(payload) = snapshot.payload(26120)
        && crate::wire::has_fields(
            payload,
            <crate::proto::Sc26120 as crate::packet::Required>::REQUIRED,
        )
    {
        doc.game_room_push = Some(payload.to_vec());
    }
    if doc.profile_slots.is_none()
        && let Some(p) = snapshot.payload(11003)
    {
        doc.import_profile_rows(p);
    }
}

pub(crate) fn upgrade_domains(
    doc: &mut crate::player::document::PlayerDocument,
    snapshot: &Snapshot,
) {
    doc.account_rows_version = 2;
    if doc.clock_rows.is_none()
        && let (Some(first), Some(end)) = (snapshot.payload(11000), snapshot.payload(11002))
    {
        doc.import_clock(first, end);
    }
    if doc.item_limits.is_none()
        && let Some(t) = doc
            .clock_rows
            .as_ref()
            .map(|c| c.captured_month(&doc.region))
    {
        doc.import_item_limits(t);
    }
    if doc.handbook_rows.is_none()
        && let Some(p) = snapshot.payload(22300)
    {
        doc.import_handbook(p);
    }
    if doc.formation_fields.is_none()
        && let Some(p) = snapshot.payload(12101)
    {
        doc.formation_fields = crate::fleet::formation::snapshot_payload(p, &[]);
    }
    if doc.academy_rows.is_none()
        && let Some(bytes) = snapshot.payload(22001)
    {
        doc.import_academy(bytes);
    }
    doc.import_capacities(snapshot);
    if doc.friend_social.is_none() {
        doc.friend_social = snapshot
            .payload(50000)
            .and_then(crate::social::friend_social::FriendSocialState::import);
    }
    if doc.mailbox.is_none()
        && doc.mail_counts.is_none()
        && let Some(bytes) = snapshot.payload(30001)
        && let Ok(p) = <crate::proto::Sc30001 as prost::Message>::decode(bytes)
        && prost::Message::encode_to_vec(&p) == bytes
    {
        doc.mail_counts = Some((p.unread_number, p.total_number));
    }
    if doc.compensation.is_none()
        && doc.compensation_counts.is_none()
        && let Some(bytes) = snapshot.payload(30101)
        && let Ok(p) = <crate::proto::Sc30101 as prost::Message>::decode(bytes)
        && prost::Message::encode_to_vec(&p) == bytes
    {
        doc.compensation_counts = Some((p.number, p.max_timestamp));
    }
    if doc.research_rows.is_none()
        && let (Some(pools), Some(plans)) = (snapshot.payload(63000), snapshot.payload(63100))
    {
        doc.import_research_rows(pools, plans);
    }
    if doc.skin_order.is_none()
        && let Some(bytes) = snapshot.payload(12201)
    {
        doc.import_skins(bytes);
    }
    if let Some(bytes) = snapshot.payload(11210) {
        crate::activity::permanent::PermanentState::import_list(doc, bytes);
    }
    if doc.apartment_order.is_none()
        && let Some(bytes) = snapshot.payload(28000)
    {
        crate::dorm3d::rows::import(doc, bytes);
    }
    if doc.activity_order.is_none()
        && let Some(payload) = snapshot.payload(11200)
    {
        doc.import_activities(payload);
    }
    if let Some(payload) = snapshot.payload(11003) {
        commander::import(doc, payload);
        if doc.commander_stats.is_none() {
            doc.import_stats(payload);
        }
        if doc.profile_slots.is_none() {
            doc.import_profile_rows(payload);
        }
    }
    if !doc
        .activity_task_progress
        .as_ref()
        .is_some_and(|s| s.imported())
        && let Some(payload) = snapshot.payload(20201)
    {
        let mut state = doc.activity_task_progress.clone().unwrap_or_default();
        if state.import(payload).is_some() {
            doc.activity_task_progress = Some(state);
        }
    }
    if !doc.chapter_session_current
        && let Some(payload) = snapshot.payload(13000)
    {
        crate::chapter::rows::import_session(doc, payload);
    }
    if doc.commission_list.is_none()
        && let Some(payload) = snapshot.payload(13002)
    {
        crate::operations::commission_run::CommissionList::import(doc, payload);
    }
    if doc.daily_rows.is_none()
        && let Some(payload) = snapshot.payload(13201)
    {
        crate::chapter::daily_rows::import(doc, payload);
    }
    if doc.build_counters.is_none()
        && let Some(payload) = snapshot.payload(12024)
    {
        crate::ship::build_retire::import_builds(doc, payload);
    }
    if doc.fleet_technology_order.is_none()
        && let Some(payload) = snapshot.payload(64000)
    {
        crate::fleet::technology::FleetTechnologyState::import(doc, payload);
    }
    if !doc.month_shop.as_ref().is_some_and(|s| s.current())
        && let Some(payload) = snapshot.payload(16200)
    {
        let mut shop = doc.month_shop.clone().unwrap_or_default();
        if shop.import(payload).is_some() && shop.valid() {
            doc.month_shop = Some(shop);
        }
    }
}

fn domain(id: u16, tag: u32) -> &'static str {
    match (id, tag) {
        (11003, 5) => "login_resources",
        (11003, _) => "login_commander",
        (12001 | 12010, 1) => "login_ships",
        (13001, 1) => "login_chapters",
        (14001, 1) => "login_equipment",
        (14001, 3) => "login_spweapons",
        (15001, 1) => "login_items",
        (17001, 3) => "login_collection",
        _ => "login_fields",
    }
}

fn insert(tx: &WriteTransaction, name: &str, key: &str, bytes: &[u8]) -> io::Result<()> {
    tx.open_table(TableDefinition::<&str, &[u8]>::new(name))
        .map_err(io::Error::other)?
        .insert(key, serde_json::to_vec(bytes)?.as_slice())
        .map_err(io::Error::other)?;
    Ok(())
}

fn has_owner(id: u16, doc: &database::Fields) -> bool {
    (id == 17001 && doc.contains_key("collection_layout"))
        || (id == 11210 && doc.contains_key("empty_permanent_list"))
        || (matches!(id, 11000 | 11002) && doc.contains_key("clock_rows"))
        || (id == 22300 && doc.contains_key("handbook_rows"))
        || (id == 12101 && doc.contains_key("formation_fields") && doc.contains_key("fleet_groups"))
        || (id == 33114 && doc.contains_key("profile_slots"))
        || (id == 22001 && doc.contains_key("academy_rows"))
        || (id == 11003 && doc.contains_key("profile_slots"))
        || (id == 50000 && doc.contains_key("friend_social"))
        || (id == 30001 && (doc.contains_key("mail_counts") || doc.contains_key("mailbox")))
        || (id == 30101
            && (doc.contains_key("compensation_counts") || doc.contains_key("compensation")))
        || (matches!(id, 63000 | 63100) && doc.contains_key("research_rows"))
        || (id == 12201 && doc.contains_key("skin_order"))
        || (id == 11210 && doc.contains_key("activity_permanent"))
        || (id == 28000 && doc.contains_key("apartment_order"))
        || (id == 11200 && doc.contains_key("activity_order"))
        || (id == 13002 && doc.contains_key("commission_list"))
        || (id == 13201 && doc.contains_key("daily_rows"))
        || (id == 64000 && doc.contains_key("fleet_technology_order"))
        || (id == 16200
            && doc
                .get("month_shop")
                .is_some_and(|s| s["calendar"].is_object()))
        || (id == 12024 && doc.contains_key("build_counters"))
        || (id == 13000 && doc.contains_key("chapter_session_current"))
        || (id == 20201
            && doc
                .get("activity_task_progress")
                .is_some_and(|s| s["order"].is_array() || s["record"].is_array()))
        || (id == 20101 && doc.get("tasks").is_some_and(|s| s["weekly"].is_object()))
        || (id == 15001 && doc.contains_key("item_layout"))
        || (id == 20001 && doc.get("tasks").is_some_and(|s| s.get("order").is_some()))
        || (id == 14001 && doc.contains_key("equipment_layout"))
        || (matches!(id, 12001 | 12010) && doc.contains_key("ship_layout"))
        || (id == 14101 && doc.contains_key("equipment_skin_order"))
        || (id == 13001 && doc.contains_key("chapter_layout"))
        || (id == 25001 && (doc.contains_key("meowfficer") || doc.contains_key("cat_fields")))
        || (id == 19001 && doc.contains_key("backyard"))
        || (id == 26120 && doc.contains_key("game_room_push"))
}

pub(crate) fn save(
    tx: &WriteTransaction,
    snapshot: &Snapshot,
    doc: &database::Fields,
) -> io::Result<()> {
    use prost::encoding::{DecodeContext, decode_key, skip_field};
    for name in [
        "login_resources",
        "login_commander",
        "login_ships",
        "login_chapters",
        "login_equipment",
        "login_spweapons",
        "login_items",
        "login_collection",
        "login_fields",
        "login_packets",
    ] {
        tx.delete_table(TableDefinition::<&str, &[u8]>::new(name))
            .map_err(io::Error::other)?;
    }
    let mut layout = Vec::new();
    for (pos, frame) in snapshot.frames().enumerate() {
        let id = frame.packet_id;
        let mut packet = Packet {
            current: false,
            id,
            index: frame.packet_index,
            fields: Vec::new(),
        };
        if has_owner(id, doc) {
            packet.current = true;
            layout.push(packet);
            continue;
        }
        if matches!(
            id,
            11003 | 12001 | 12010 | 12101 | 13001 | 14001 | 15001 | 17001
        ) {
            let columns = if id == 11003 {
                commander::columns(&frame.payload)
            } else {
                Default::default()
            };
            let mut remaining = frame.payload.as_slice();
            let mut slot = 0;
            while !remaining.is_empty() {
                let start = remaining;
                let (tag, wire) = decode_key(&mut remaining).map_err(|_| invalid())?;
                skip_field(wire, tag, &mut remaining, DecodeContext::default())
                    .map_err(|_| invalid())?;
                let bytes = &start[..start.len() - remaining.len()];
                if let Some(&column) = columns.get(&tag) {
                    packet.fields.push((column.to_owned(), "value".into()));
                    slot += 1;
                    continue;
                }
                if id != 12101 || tag != 1 || wire != prost::encoding::WireType::LengthDelimited {
                    let name = domain(id, tag);
                    let nested = crate::wire::WireMessage::parse(bytes)
                        .and_then(|msg| msg.fields.into_iter().next())
                        .and_then(|field| crate::wire::WireMessage::parse(field.value.as_bytes()?))
                        .and_then(|row| row.last_varint(1));
                    let key = match nested {
                        Some(key) => format!("{key}:{pos}:{slot}"),
                        None => format!("{pos}:{slot}"),
                    };
                    if matches!(name, "login_resources" | "login_items")
                        && doc
                            .get("inventory")
                            .is_some_and(|v| v.get("current").is_some())
                    {
                        let mut field =
                            crate::wire::WireMessage::parse(bytes).ok_or_else(invalid)?;
                        let crate::wire::WireValue::LengthDelimited(row) =
                            &mut field.fields.first_mut().ok_or_else(invalid)?.value
                        else {
                            return Err(invalid());
                        };
                        let mut message =
                            crate::wire::WireMessage::parse(row).ok_or_else(invalid)?;
                        message.set_varint(2, 0);
                        *row = message.encode();
                        insert(tx, name, &key, &field.encode())?;
                    } else {
                        insert(tx, name, &key, bytes)?;
                    }
                    packet.fields.push((name.into(), key));
                }
                slot += 1;
            }
        } else {
            let key = format!("{id}:{pos}");
            insert(tx, "login_packets", &key, &frame.payload)?;
            packet.fields.push(("login_packets".into(), key));
        }
        layout.push(packet);
    }
    tx.open_table(ORDER)
        .map_err(io::Error::other)?
        .insert("frames", serde_json::to_vec(&layout)?.as_slice())
        .map_err(io::Error::other)?;
    Ok(())
}

pub(crate) fn release_inputs(
    tx: &WriteTransaction,
    old: &database::Fields,
    new: &database::Fields,
) -> io::Result<()> {
    if !super::snapshot::IDS
        .iter()
        .any(|&id| has_owner(id, new) && !has_owner(id, old))
    {
        return Ok(());
    }
    if !tx
        .list_tables()
        .map_err(io::Error::other)?
        .any(|t| t.name() == ORDER.name())
    {
        return Ok(());
    }
    let mut order = tx.open_table(ORDER).map_err(io::Error::other)?;
    let mut layout: Vec<Packet> = serde_json::from_slice(
        order
            .get("frames")
            .map_err(io::Error::other)?
            .ok_or_else(invalid)?
            .value(),
    )?;
    let mut changed = false;
    let mut empty = std::collections::BTreeSet::new();
    for packet in &mut layout {
        if packet.current || !has_owner(packet.id, new) || has_owner(packet.id, old) {
            continue;
        }
        for (name, key) in std::mem::take(&mut packet.fields) {
            if !matches!(
                name.as_str(),
                "login_fields"
                    | "login_packets"
                    | "login_commander"
                    | "login_resources"
                    | "login_equipment"
                    | "login_items"
                    | "login_collection"
                    | "login_spweapons"
                    | "login_ships"
                    | "login_chapters"
            ) {
                continue;
            }
            let mut table = tx
                .open_table(TableDefinition::<&str, &[u8]>::new(&name))
                .map_err(io::Error::other)?;
            table.remove(key.as_str()).map_err(io::Error::other)?;
            if table.is_empty().map_err(io::Error::other)? {
                empty.insert(name);
            }
        }
        packet.current = true;
        changed = true;
    }
    if changed {
        order
            .insert("frames", serde_json::to_vec(&layout)?.as_slice())
            .map_err(io::Error::other)?;
    }
    for name in empty {
        tx.delete_table(TableDefinition::<&str, &[u8]>::new(&name))
            .map_err(io::Error::other)?;
    }
    Ok(())
}

pub enum Source {
    Uninitialized,
    Empty,
    Saved(Snapshot),
}

pub fn source(input: &Path, region: Region, id: u32) -> io::Result<Source> {
    let path = database::path(input);
    if !path.try_exists()? {
        return Ok(Source::Uninitialized);
    }
    let db = database::open(&path)?;
    let Some(doc) = database::read(&db)? else {
        return Ok(Source::Uninitialized);
    };
    let tx = db.begin_read().map_err(io::Error::other)?;
    let order = match tx.open_table(ORDER) {
        Ok(table) => table,
        Err(redb::TableError::TableDoesNotExist(_)) => return Ok(Source::Empty),
        Err(e) => return Err(io::Error::other(e)),
    };
    let layout: Vec<Packet> = serde_json::from_slice(
        order
            .get("frames")
            .map_err(io::Error::other)?
            .ok_or_else(invalid)?
            .value(),
    )?;
    let account: crate::player::document::PlayerDocument =
        serde_json::from_value(serde_json::Value::Object(doc))?;
    let mut ship_groups = account.ship_layout.as_ref().map(|groups| groups.iter());
    let base_ship_count = account.base_ship_count();
    let now = crate::network::router::Clock::unix_seconds(&crate::network::router::SystemClock);
    let mut frames = Vec::new();
    for packet in layout {
        let body = if matches!(packet.id, 12001 | 12010)
            && let Some(groups) = &mut ship_groups
        {
            crate::ship::rows::packet(
                groups.next().ok_or_else(invalid)?,
                &account.ship_rows,
                account.ship_weapons(),
                Some(&account.normal_ship_templates),
            )
            .ok_or_else(invalid)?
        } else if let Some(bytes) = account.current_login_packet(packet.id, now) {
            bytes
        } else if packet.current {
            return Err(invalid());
        } else {
            let mut payload = Vec::new();
            for (name, key) in packet.fields {
                if packet.id == 11003
                    && let Some(bytes) = commander::field(&account, &name)
                {
                    payload.extend(bytes.ok_or_else(invalid)?);
                    continue;
                }
                let table = tx
                    .open_table(TableDefinition::<&str, &[u8]>::new(&name))
                    .map_err(io::Error::other)?;
                let bytes: Vec<u8> = serde_json::from_slice(
                    table
                        .get(key.as_str())
                        .map_err(io::Error::other)?
                        .ok_or_else(invalid)?
                        .value(),
                )?;
                payload.extend(bytes);
            }
            match packet.id {
                12101 => crate::fleet::formation::snapshot_payload(
                    &payload,
                    account.fleet_groups.as_deref().ok_or_else(invalid)?,
                )
                .ok_or_else(invalid)?,
                11003 | 15001
                    if let Some(current) =
                        account.inventory.as_ref().and_then(|v| v.current.as_ref()) =>
                {
                    if packet.id == 11003 {
                        crate::inventory::ledger::project_resources(&payload, current)
                    } else {
                        crate::inventory::ledger::project_items(&payload, current)
                    }
                    .ok_or_else(invalid)?
                }
                11002 if account.ship_layout.is_some() => {
                    let mut end = crate::wire::WireMessage::parse(&payload).ok_or_else(invalid)?;
                    if end.last_varint(3) != Some(base_ship_count) {
                        end.set_varint(3, base_ship_count);
                        payload = end.encode();
                    }
                    payload
                }
                _ => payload,
            }
        };
        let body = account
            .login_wire_forms
            .get(&packet.id)
            .and_then(|form| form.restore(&body))
            .unwrap_or(body);
        frames.extend(encode_frame(packet.id, packet.index, &body).ok_or_else(invalid)?);
    }
    let snapshot = Snapshot::from_bytes(&frames, region, id)?;
    if let Some(current) = account.inventory.and_then(|i| i.current) {
        let _ = snapshot.inventory.set(Some(current));
    }
    Ok(Source::Saved(snapshot))
}
