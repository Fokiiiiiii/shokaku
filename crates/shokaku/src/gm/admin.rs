use crate::{
    gm::command::{self as gm, Target},
    inventory::ledger::DropKind,
    login::{projection, roster::Roster},
    network::router::{Commander, Ctx, Push, Reply},
    player::gamedata::GameData,
    player::rename::RenameRules,
    player::{document::PlayerDocument, store::StoreError},
    proto::{
        Cs11100, Sc11003, Sc11101, Sc11200, Sc12201, Sc13001, Sc14001, Sc15001, Shipinfo,
        Spweaponinfo,
    },
    protocol::{Frame, read_frame},
    wire::WireMessage,
};
use prost::Message;
use serde::Deserialize;
use serde_json::{Value, json};

pub struct Error {
    pub status: u16,
    pub message: String,
}

impl Error {
    pub fn new(status: u16, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
        }
    }
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Collection {
    Ships,
    Skins,
    Items,
    Equipment,
    Chapters,
    Events,
}

pub struct Filter<'a> {
    pub id: Option<u32>,
    pub query: &'a str,
    pub offset: usize,
    pub limit: usize,
}

impl Filter<'_> {
    fn apply(&self, rows: Vec<Value>) -> Value {
        let query = search_key(self.query);
        let mut rows: Vec<_> = rows
            .into_iter()
            .filter(|row| {
                self.id
                    .is_none_or(|id| row["id"] == id || row["template_id"] == id)
                    && (query.is_empty()
                        || ["id", "template_id", "group_id", "stage", "name", "nickname"]
                            .iter()
                            .any(|key| match &row[key] {
                                Value::String(name) => search_key(name).contains(&query),
                                Value::Number(id) => id.to_string().contains(&query),
                                _ => false,
                            }))
            })
            .collect();
        rows.sort_by_key(|row| row["id"].as_u64());
        let total = rows.len();
        let results: Vec<_> = rows
            .into_iter()
            .skip(self.offset)
            .take(self.limit)
            .collect();
        json!({"total": total, "count": results.len(), "results": results})
    }
}

fn search_key(text: &str) -> String {
    gm::normalize(text).to_lowercase().replace(['–', '－'], "-")
}

fn project(ctx: &Ctx<'_>, id: u32, doc: &PlayerDocument) -> Option<Vec<Frame>> {
    let bytes = projection::project_with_data(
        ctx.snapshot?,
        id,
        &Frame {
            marker: 0,
            packet_id: 11001,
            packet_index: 0,
            payload: vec![8, 0],
        },
        doc,
        ctx.clock.unix_seconds(),
        ctx.grant,
        &RenameRules::from_gamedata(ctx.gamedata),
        ctx.gamedata,
    )?;
    let mut input = bytes.as_slice();
    let mut frames = Vec::new();
    while let Some(frame) = read_frame(&mut input).ok()? {
        frames.push(frame);
    }
    Some(frames)
}

fn packet<M: Message + Default>(frames: &[Frame], id: u16) -> Option<M> {
    M::decode(
        frames
            .iter()
            .find(|frame| frame.packet_id == id)?
            .payload
            .as_slice(),
    )
    .ok()
}

fn read<R>(
    ctx: &Ctx<'_>,
    commander: Commander,
    query: impl FnOnce(&PlayerDocument, &[Frame]) -> Option<R>,
) -> Result<R, Error> {
    ctx.player_state
        .ok_or_else(|| Error::new(503, "player state is unavailable"))?
        .read(Some(commander.0), |doc| {
            query(doc, &project(ctx, commander.0, doc)?)
        })
        .flatten()
        .ok_or_else(|| Error::new(503, "player state cannot be projected"))
}

pub fn account(ctx: &Ctx<'_>, commander: Commander) -> Result<Value, Error> {
    read(ctx, commander, |doc, frames| {
        let player: Sc11003 = packet(frames, 11003)?;
        let resources: Vec<_> = player
            .resource_list
            .into_iter()
            .map(|resource| {
                let id = resource.r#type;
                let name = ctx
                    .gamedata
                    .and_then(|data| data.player_resources.get(&id))
                    .and_then(|row| row["name"].as_str());
                json!({"id": id, "name": name, "count": resource.num})
            })
            .collect();
        let (level, exp) = doc
            .commander_progress(ctx.gamedata)
            .unwrap_or((player.level, player.exp));
        Some(json!({
            "account_id": doc.account_id, "commander_id": player.id,
            "name": player.name, "level": level, "exp": exp, "resources": resources
        }))
    })
}

fn chapter_labels(id: u32, row: Option<&Value>) -> (Option<&str>, String) {
    let name = row.and_then(|row| row["name"].as_str());
    let stage = row
        .and_then(|row| row["chapter_name"].as_str())
        .filter(|stage| !stage.is_empty())
        .map_or_else(|| id.to_string(), |stage| stage.replace(['–', '－'], "-"));
    (name, stage)
}

fn event_name(data: &GameData, id: u32) -> Option<&str> {
    if let Some(name) = crate::gm::event::event_name(data, id) {
        return Some(name);
    }
    let row = data.activity_template(id)?;
    ["name", "title", "title_res_tag"]
        .into_iter()
        .find_map(|key| row[key].as_str().filter(|name| !name.is_empty()))
}

pub fn owned(
    ctx: &Ctx<'_>,
    commander: Commander,
    collection: Collection,
    filter: &Filter<'_>,
) -> Result<Value, Error> {
    let data = ctx.gamedata;
    let rows = read(ctx, commander, |_, frames| {
        Some(match collection {
            Collection::Ships => {
                let mut ships = Vec::new();
                for frame in frames.iter().filter(|frame| matches!(frame.packet_id, 12001 | 12010)) {
                    let list = WireMessage::parse(&frame.payload)?;
                    for record in list.repeated(1) {
                        let bytes = crate::login::snapshot::normalize_snapshot_ship(record.as_bytes()?)?;
                        ships.push(Shipinfo::decode(bytes.as_slice()).ok()?);
                    }
                }
                ships.into_iter().map(|ship| {
                    let group = data.and_then(|data| data.ship_template(ship.template_id))
                        .map(|template| template.group_type);
                    let name = data.and_then(|data| data.ship_statistics(ship.template_id))
                        .map(|stats| &stats.name);
                    json!({
                        "id": ship.id, "template_id": ship.template_id, "group_id": group,
                        "name": name, "nickname": ship.name, "level": ship.level,
                        "skin_id": ship.skin_id, "locked": ship.is_locked != 0
                    })
                }).collect()
            }
            Collection::Skins => {
                let now = ctx.clock.unix_seconds();
                packet::<Sc12201>(frames, 12201)?.skin_list.into_iter()
                    .filter(|skin| skin.time == 0 || skin.time > now)
                    .map(|skin| {
                        let name = data.and_then(|data| data.skin(skin.id)).map(|row| &row.name);
                        json!({"id": skin.id, "name": name, "expires_at": skin.time})
                    }).collect()
            }
            Collection::Items => packet::<Sc15001>(frames, 15001)?.item_list.into_iter()
                .filter(|item| item.count > 0)
                .map(|item| {
                    let name = data.and_then(|data| data.item(item.id)).map(|row| &row.name);
                    json!({"id": item.id, "name": name, "count": item.count})
                }).collect(),
            Collection::Equipment => packet::<Sc14001>(frames, 14001)?.equip_list.into_iter()
                .filter(|item| item.count > 0)
                .map(|item| {
                    let name = data.and_then(|data| data.world_config("equip_data_statistics", item.id))
                        .and_then(|row| row["name"].as_str());
                    json!({"id": item.id, "name": name, "count": item.count})
                }).collect(),
            Collection::Chapters => packet::<Sc13001>(frames, 13001)?.chapter_list.into_iter()
                .map(|chapter| {
                    let (name, stage) = chapter_labels(chapter.id, data.and_then(|data| data.chapter_templates.get(&chapter.id)));
                    json!({
                        "id": chapter.id, "name": name, "stage": stage, "progress": chapter.progress,
                        "defeat_count": chapter.defeat_count, "today_defeat_count": chapter.today_defeat_count
                    })
                }).collect(),
            Collection::Events => {
                let now = ctx.clock.unix_seconds();
                packet::<Sc11200>(frames, 11200)?.activity_list.into_iter()
                    .filter(|event| event.stop_time == 0 || event.stop_time > now)
                    .map(|event| {
                        let name = data.and_then(|data| event_name(data, event.id));
                        json!({"id": event.id, "name": name, "ends_at": event.stop_time})
                    }).collect()
            }
        })
    })?;
    Ok(filter.apply(rows))
}

pub fn search(ctx: &Ctx<'_>, collection: Collection, filter: &Filter<'_>) -> Result<Value, Error> {
    let data = ctx
        .gamedata
        .ok_or_else(|| Error::new(503, "GameData is unavailable"))?;
    let simple = |(id, name): (u32, &str)| json!({"id": id, "name": name});
    let rows = match collection {
        Collection::Ships => {
            let template_id = filter.id.or_else(|| filter.query.parse().ok());
            if let Some((template, stats)) = template_id
                .and_then(|id| Some((data.ship_template(id)?, data.ship_statistics(id)?)))
            {
                vec![
                    json!({"id": template.group_type, "template_id": template.id, "name": stats.name}),
                ]
            } else {
                gm::names(data, Target::Ship)
                    .into_iter()
                    .map(simple)
                    .collect()
            }
        }
        Collection::Skins => gm::names(data, Target::Skin)
            .into_iter()
            .map(simple)
            .collect(),
        Collection::Items => gm::names(data, Target::Item)
            .into_iter()
            .map(simple)
            .collect(),
        Collection::Equipment => crate::gm::equipment::names(data).map(simple).collect(),
        Collection::Chapters => data
            .chapter_templates
            .iter()
            .map(|(&id, row)| {
                let (name, stage) = chapter_labels(id, Some(row));
                json!({"id": id, "name": name, "stage": stage})
            })
            .collect(),
        Collection::Events => data
            .world_configs("activity_template")
            .map(|(id, _)| {
                json!({
                    "id": id, "name": event_name(data, id),
                    "can_toggle": crate::gm::event::can_toggle(data, id)
                })
            })
            .collect(),
    };
    Ok(filter.apply(rows))
}

pub fn gm_unavailable(ctx: &Ctx<'_>) -> &'static str {
    gm::unavailable(ctx)
}

fn command_parts(text: &str) -> (&str, &str) {
    let text = text.strip_prefix(['/', '$']).unwrap_or(text);
    text.split_once(' ').unwrap_or((text, ""))
}

pub fn is_kick_command(text: &str) -> bool {
    command_parts(&gm::normalize(text))
        .0
        .eq_ignore_ascii_case("kick")
}

pub fn command(ctx: &Ctx<'_>, commander: Commander, text: &str) -> Reply<Sc11101> {
    let normalized = gm::normalize(text);
    let (cmd, args) = command_parts(&normalized);
    let cmd = cmd.to_ascii_lowercase();
    let (arg1, arg2) = if matches!(cmd.as_str(), "world" | "into") {
        args.split_once(' ').unwrap_or((args, ""))
    } else {
        (args, "")
    };
    gm::command(
        ctx,
        commander,
        Cs11100 {
            cmd,
            arg1: (!arg1.is_empty()).then(|| arg1.to_owned()),
            arg2: (!arg2.is_empty()).then(|| arg2.to_owned()),
            ..Default::default()
        },
    )
    .unwrap_or_else(|| gm::response(1, gm::invalid(ctx)))
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stock {
    Resource,
    Item,
    Equipment,
}

#[derive(Deserialize)]
#[serde(untagged)]
pub enum TargetKey {
    Id(u32),
    Name(String),
}

impl std::fmt::Display for TargetKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Id(id) => id.fmt(f),
            Self::Name(name) => name.fmt(f),
        }
    }
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum Action {
    AddResource {
        target: TargetKey,
        count: u32,
    },
    AddItem {
        target: TargetKey,
        count: Option<u32>,
    },
    AddShip {
        target: TargetKey,
    },
    AddSkin {
        target: TargetKey,
    },
    AddEquipment {
        target: TargetKey,
        count: Option<u32>,
    },
    MaxShip {
        target: TargetKey,
    },
    SetLevel {
        level: u32,
    },
    ClearChapter {
        target: TargetKey,
        through: Option<TargetKey>,
    },
    OpenEvent {
        target: TargetKey,
        days: Option<u32>,
    },
    CloseEvent {
        target: TargetKey,
    },
    Kick,
    ResetWorld,
    SetCount {
        kind: Stock,
        id: u32,
        count: u32,
    },
    DeleteItem {
        id: u32,
    },
    DeleteShip {
        id: u32,
    },
}

pub fn action(
    ctx: &Ctx<'_>,
    commander: Commander,
    action: Action,
) -> Result<Reply<Sc11101>, Error> {
    let text = match action {
        Action::AddResource { target, count } => format!("res add {target} {count}"),
        Action::AddItem { target, count } => format!("item add {target} {}", count.unwrap_or(1)),
        Action::AddShip { target } => format!("ship add {target}"),
        Action::AddSkin { target } => format!("skin add {target}"),
        Action::AddEquipment { target, count } => {
            format!("equip add {target} {}", count.unwrap_or(1))
        }
        Action::MaxShip { target } => format!("ship max {target}"),
        Action::SetLevel { level } => format!("level set {level}"),
        Action::ClearChapter { target, through } => match through {
            Some(end) => format!("chapter clear {target} {end}"),
            None => format!("chapter clear {target}"),
        },
        Action::OpenEvent { target, days } => format!("event on {target} {}", days.unwrap_or(7)),
        Action::CloseEvent { target } => format!("event off {target}"),
        Action::Kick => "kick".into(),
        Action::ResetWorld => "world reset".into(),
        Action::SetCount { kind, id, count } => return set_count(ctx, commander, kind, id, count),
        Action::DeleteItem { id } => return set_count(ctx, commander, Stock::Item, id, 0),
        Action::DeleteShip { id } => {
            return update(ctx, commander, |doc| delete_ship(ctx, commander, doc, id));
        }
    };
    Ok(command(ctx, commander, &text))
}

fn update(
    ctx: &Ctx<'_>,
    commander: Commander,
    apply: impl FnOnce(&mut PlayerDocument) -> Result<Reply<Sc11101>, Error>,
) -> Result<Reply<Sc11101>, Error> {
    match ctx
        .player_state
        .and_then(|state| state.write(Some(commander.0), apply))
    {
        Some(Ok(reply)) => Ok(reply),
        Some(Err(StoreError::Rejected(error))) => Err(error),
        Some(Err(_)) => Err(Error::new(500, "player state could not be saved")),
        None => Err(Error::new(503, "player state is unavailable")),
    }
}

fn set_count(
    ctx: &Ctx<'_>,
    commander: Commander,
    kind: Stock,
    id: u32,
    count: u32,
) -> Result<Reply<Sc11101>, Error> {
    let data = ctx
        .gamedata
        .ok_or_else(|| Error::new(503, "GameData is unavailable"))?;
    let valid = match kind {
        Stock::Resource => data.player_resources.contains_key(&id),
        Stock::Item => data.item(id).is_some(),
        Stock::Equipment => data.equipment_templates.contains_key(&id),
    };
    if !valid {
        return Err(Error::new(404, format!("unknown ID {id}")));
    }
    update(ctx, commander, |doc| {
        if let Stock::Equipment = kind {
            let equipment = doc.equipment_mut();
            equipment.counts.insert(id, count);
            if !equipment.valid() {
                return Err(Error::new(409, "equipment override limit reached"));
            }
            let bag =
                crate::gm::equipment::bag_push(ctx, doc).map_err(|error| Error::new(500, error))?;
            return Ok(gm::response(0, format!("{id} = {count}")).with_push(14001, &bag));
        }
        let kind = match kind {
            Stock::Resource => DropKind::Resource,
            _ => DropKind::Item,
        };
        gm::update_inventory(ctx, doc, kind, id, count, true)
            .map_err(|error| Error::new(500, error))
    })
}

#[derive(Clone, PartialEq, Message)]
struct SpweaponPush {
    #[prost(message, repeated, tag = "1")]
    spweapon_list: Vec<Spweaponinfo>,
}

fn delete_ship(
    ctx: &Ctx<'_>,
    commander: Commander,
    doc: &mut PlayerDocument,
    id: u32,
) -> Result<Reply<Sc11101>, Error> {
    let unavailable = || Error::new(503, "ship roster is unavailable");
    let snapshot = ctx.snapshot.ok_or_else(unavailable)?;
    let roster = Roster::new(snapshot, ctx.grant, doc);
    if !roster.owned_ids().contains(&id) {
        return Err(Error::new(404, format!("ship {id} is not owned")));
    }
    let before = project(ctx, commander.0, doc).ok_or_else(unavailable)?;
    let player: Sc11003 = packet(&before, 11003).ok_or_else(unavailable)?;
    let snapshot_groups = snapshot.fleet_groups();
    let groups = doc.fleet_groups.as_ref().or(snapshot_groups.as_ref());
    if roster.owned_ids().len() == 1
        || player.character.iter().any(|ship| ship.key == id)
        || groups.is_some_and(|groups| {
            crate::fleet::formation::contains_ship(groups, id).unwrap_or(true)
        })
    {
        return Err(Error::new(
            409,
            "the ship is assigned to a fleet or secretary, or is the last ship",
        ));
    }
    let old_bag: Sc14001 = packet(&before, 14001).ok_or_else(unavailable)?;
    crate::ship::build_retire::retire_ships(ctx, doc, &[id], old_bag.clone(), None)
        .map_err(|()| Error::new(409, "ship could not be removed"))?;
    if let Some(gm) = &mut doc.gm {
        gm.ships.remove(&id);
    }
    let frames = project(ctx, commander.0, doc).ok_or_else(unavailable)?;
    let new_bag: Sc14001 = packet(&frames, 14001).ok_or_else(unavailable)?;
    let mut reply = gm::response(0, format!("Removed ship {id}"));
    reply.pushes.extend(
        frames
            .into_iter()
            .filter(|frame| matches!(frame.packet_id, 12001 | 12010 | 11003 | 14101))
            .map(|frame| Push {
                packet_id: frame.packet_id,
                payload: frame.payload,
            }),
    );
    if old_bag.equip_list != new_bag.equip_list {
        let bag =
            crate::gm::equipment::bag_push(ctx, doc).map_err(|error| Error::new(500, error))?;
        reply = reply.with_push(14001, &bag);
    }
    let spweapon_list: Vec<_> = new_bag
        .spweapon_list
        .into_iter()
        .filter(|weapon| !old_bag.spweapon_list.contains(weapon))
        .collect();
    if !spweapon_list.is_empty() {
        reply = reply.with_push(14200, &SpweaponPush { spweapon_list });
    }
    Ok(reply)
}
