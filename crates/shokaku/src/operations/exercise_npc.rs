use crate::{
    inventory::ledger::{Drop, DropKind, Inventory},
    login::{Region, roster::Roster},
    network::router::{Commander, Ctx, Reply, Router},
    packet::Packet,
    player::gamedata::GameData,
    player::{document::PlayerDocument, exercise::MAX_REPLACE_RIVAL_COUNT},
    proto::{
        Cs18001, Cs18003, Cs18104, Cs40001, Cs40003, Displayinfo, Dropinfo, Sc18002, Sc18004,
        Sc18105, Sc40002, Sc40004, ShipExp, Shipinfo, Targetinfo,
    },
};
use prost::Message;
use serde::{Deserialize, Serialize};

pub(crate) const SYSTEM_DUEL: u32 = 3;
const NPC_ID: u32 = 900_000_000;
const MERIT: u32 = 3;
const DAY: u32 = 86_400;
const SEASON: u32 = 14 * DAY;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Progress {
    season: u32,
    day: u32,
    generation: u32,
    best_rank: u32,
    attacks: u32,
    wins: u32,
}

#[derive(Clone, PartialEq, Message)]
struct Update {
    #[prost(uint32, required, tag = "1")]
    score: u32,
    #[prost(uint32, required, tag = "2")]
    rank: u32,
    #[prost(message, repeated, tag = "3")]
    target_list: Vec<Targetinfo>,
}

struct Status;
impl Packet for Status {
    const REQUEST: u16 = 18001;
    const RESPONSE: u16 = 18002;
    type Request = Cs18001;
    type Response = Sc18002;
}

struct Refresh;
impl Packet for Refresh {
    const REQUEST: u16 = 18003;
    const RESPONSE: u16 = 18004;
    type Request = Cs18003;
    type Response = Sc18004;
}

struct Detail;
impl Packet for Detail {
    const REQUEST: u16 = 18104;
    const RESPONSE: u16 = 18105;
    type Request = Cs18104;
    type Response = Sc18105;
}

pub fn router(router: Router) -> Router {
    router
        .authed::<Status, _>(status)
        .authed::<Refresh, _>(refresh)
        .authed::<Detail, _>(detail)
}

fn targets(doc: &PlayerDocument) -> Vec<Targetinfo> {
    doc.exercise
        .target_list
        .iter()
        .filter_map(|bytes| Targetinfo::decode(bytes.as_slice()).ok())
        .map(|mut target| {
            for ship in target
                .vanguard_ship_list
                .iter_mut()
                .chain(&mut target.main_ship_list)
            {
                crate::ship::equipment_build_quick::fill_empty_slots(&mut ship.equip_info_list);
            }
            target
        })
        .collect()
}

fn redraw(ctx: &Ctx<'_>, doc: &mut PlayerDocument, generation: u32) -> Option<Vec<Targetinfo>> {
    let data = ctx.gamedata?;
    let roster = Roster::new(ctx.snapshot?, ctx.grant, doc);
    let mut vanguard = Vec::new();
    let mut main = Vec::new();
    for ship in roster.ships() {
        let Some(kind) = data
            .ship_statistics(ship.template_id / 10 * 10 + 1)
            .and_then(|row| row.kind)
        else {
            continue;
        };
        let team = match kind {
            1..=3 => &mut vanguard,
            4..=7 => &mut main,
            _ => continue,
        };
        team.push(ship.id);
    }
    let mut output = Vec::new();
    let first = generation % 1_000_000 * 4;
    for slot in 0..4 {
        let id = NPC_ID + first + slot + 1;
        let level = 20 + slot * 25;
        let pick = |team: &[u32], fallback: u32, side: u32| -> Option<Shipinfo> {
            let index = first as usize + (slot * 3) as usize;
            let owned = team
                .get(index % team.len().max(1))
                .and_then(|&id| roster.ship_bytes(id))
                .and_then(|bytes| crate::login::snapshot::normalize_snapshot_ship(&bytes))
                .and_then(|bytes| Shipinfo::decode(bytes.as_slice()).ok());
            let mut ship = owned.or_else(|| basic_ship(data, fallback, level))?;
            ship.id = id + 10_000_000 * side;
            ship.name = None;
            ship.skin_id = 0;
            ship.propose = 0;
            ship.level = ship.level.min(level);
            Some(ship)
        };
        let (Some(vanguard), Some(main)) = (pick(&vanguard, 101171, 1), pick(&main, 106011, 2))
        else {
            break;
        };
        output.push(Targetinfo {
            id,
            level: vanguard.level.max(main.level),
            name: format!("演習艦隊 NPC {}", first + slot + 1),
            score: doc.exercise.score + slot * 15,
            rank: slot + 2,
            display: Some(Displayinfo {
                icon: vanguard.template_id,
                ..Default::default()
            }),
            vanguard_ship_list: vec![vanguard],
            main_ship_list: vec![main],
        });
    }
    doc.exercise.target_list = output.iter().map(Message::encode_to_vec).collect();
    Some(output)
}

fn basic_ship(data: &GameData, id: u32, level: u32) -> Option<Shipinfo> {
    let template = data.ship_template(id)?;
    let mut equip_info_list = [
        &template.equip_id_1,
        &template.equip_id_2,
        &template.equip_id_3,
    ]
    .into_iter()
    .map(|item| crate::proto::EquipskinInfo {
        id: item
            .as_ref()
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(0) as u32,
        skin_id: 0,
    })
    .collect();
    crate::ship::equipment_build_quick::fill_empty_slots(&mut equip_info_list);
    Some(Shipinfo {
        template_id: id,
        level,
        max_level: level,
        energy: template.energy.unwrap_or(150),
        intimacy: 10_000,
        equip_info_list,
        skill_id_list: template
            .buff_list_display
            .iter()
            .map(|&skill_id| crate::proto::Shipskill {
                skill_id,
                skill_lv: 1,
                skill_exp: 0,
            })
            .collect(),
        ..Default::default()
    })
}

fn prepare(ctx: &Ctx<'_>, doc: &mut PlayerDocument) -> Option<()> {
    if doc
        .exercise_rivals
        .as_ref()
        .is_some_and(|rivals| !rivals.is_empty())
    {
        return Some(());
    }
    let now = ctx.clock.unix_seconds();
    let region = Region::parse(&doc.region)?;
    let origin = crate::login::monday_reference(region);
    let age = now.saturating_sub(origin);
    let season = age / SEASON;
    let day = age / DAY;
    let next = origin
        + day * DAY
        + match age % DAY {
            0..43_200 => 43_200,
            43_200..64_800 => 64_800,
            _ => DAY,
        };
    let progress = doc.exercise_npc.get_or_insert_with(|| Progress {
        season,
        day,
        best_rank: 1,
        ..Default::default()
    });
    if doc.exercise.fight_count_reset_time == 0 {
        if doc.exercise.fight_count == 0 {
            doc.exercise.fight_count = 10;
        }
        doc.exercise.flash_target_count = MAX_REPLACE_RIVAL_COUNT;
    } else if progress.season != season {
        progress.season = season;
        progress.best_rank = 1;
        doc.exercise.score = 0;
        doc.exercise.target_list.clear();
    }
    if doc.exercise.fight_count_reset_time != 0 && now >= doc.exercise.fight_count_reset_time {
        let previous = doc.exercise.fight_count_reset_time.saturating_sub(origin);
        let missed = (day - previous / DAY) * 3
            + match age % DAY {
                0..43_200 => 0,
                43_200..64_800 => 1,
                _ => 2,
            }
            + 1
            - match previous % DAY {
                0..43_200 => 0,
                43_200..64_800 => 1,
                _ => 2,
            };
        doc.exercise.fight_count = (doc.exercise.fight_count + 5 * missed).min(10);
    }
    if progress.day != day {
        progress.day = day;
        doc.exercise.flash_target_count = MAX_REPLACE_RIVAL_COUNT;
    }
    doc.exercise.fight_count_reset_time = next;
    doc.exercise.rank = 1;
    let generation = progress.generation;
    if doc.exercise.target_list.is_empty() {
        redraw(ctx, doc, generation)?;
    }
    Some(())
}

fn status(ctx: &Ctx<'_>, commander: Commander, req: Cs18001) -> Option<Sc18002> {
    if req.r#type != 0 {
        return None;
    }
    ctx.player_state?
        .write(Some(commander.0), |doc| {
            prepare(ctx, doc).ok_or(())?;
            let exercise = &doc.exercise;
            Ok::<_, ()>(Sc18002 {
                score: exercise.score,
                rank: exercise.rank,
                fight_count: exercise.fight_count,
                fight_count_reset_time: exercise.fight_count_reset_time,
                flash_target_count: MAX_REPLACE_RIVAL_COUNT
                    .saturating_sub(exercise.flash_target_count),
                vanguard_ship_id_list: exercise.vanguard_ship_id_list.clone(),
                main_ship_id_list: exercise.main_ship_id_list.clone(),
                target_list: targets(doc),
            })
        })?
        .ok()
}

fn refresh(ctx: &Ctx<'_>, commander: Commander, req: Cs18003) -> Option<Sc18004> {
    if req.r#type != 0 {
        return None;
    }
    let state = ctx.player_state?;
    if state.read(Some(commander.0), |doc| {
        doc.exercise_rivals
            .as_ref()
            .is_some_and(|rivals| !rivals.is_empty())
    })? {
        let request = crate::protocol::Frame {
            marker: 0,
            packet_id: Refresh::REQUEST,
            packet_index: 0,
            payload: req.encode_to_vec(),
        };
        let frames = state.replace_rivals(&request, Some(commander.0))?;
        let response = Sc18004::decode(frames.first()?.payload.as_slice()).ok()?;
        return Some(response);
    }
    let result = state.write(Some(commander.0), |doc| {
        prepare(ctx, doc).ok_or(1u32)?;
        if doc.exercise.flash_target_count == 0 {
            return Err(2);
        }
        let progress = doc.exercise_npc.as_mut().ok_or(1u32)?;
        progress.generation += 1;
        let generation = progress.generation;
        let target_list = redraw(ctx, doc, generation)
            .filter(|list| !list.is_empty())
            .ok_or(1u32)?;
        doc.exercise.flash_target_count -= 1;
        Ok(Sc18004 {
            result: 0,
            target_list,
        })
    })?;
    Some(result.unwrap_or_else(|error| Sc18004 {
        result: match error {
            crate::player::store::StoreError::Rejected(result) => result,
            _ => 1,
        },
        ..Default::default()
    }))
}

fn detail(ctx: &Ctx<'_>, commander: Commander, req: Cs18104) -> Option<Sc18105> {
    let state = ctx.player_state?;
    let id = req.id;
    let info = state.read(Some(commander.0), |doc| {
        targets(doc).into_iter().find(|rival| rival.id == id)
    })?;
    if let Some(info) = info {
        return Some(Sc18105 { info });
    }
    let request = crate::protocol::Frame {
        marker: 0,
        packet_id: Detail::REQUEST,
        packet_index: 0,
        payload: req.encode_to_vec(),
    };
    let response = state.respond(&request, Some(commander.0))?;
    Sc18105::decode(response.payload.as_slice()).ok()
}

pub(crate) fn begin(ctx: &Ctx<'_>, commander: Commander, req: Cs40001) -> Option<Sc40002> {
    let valid = ctx
        .player_state?
        .write(Some(commander.0), |doc| {
            prepare(ctx, doc).ok_or(())?;
            Ok::<_, ()>(
                doc.exercise.fight_count != 0
                    && targets(doc).iter().any(|rival| rival.id == req.data),
            )
        })?
        .unwrap_or(false);
    Some(Sc40002 {
        result: u32::from(!valid),
        key: Some(ctx.clock.unix_seconds() % 10_000),
        ..Default::default()
    })
}

fn rank(data: &GameData, score: u32) -> (u32, u32, u32) {
    data.world_configs("arena_data_rank")
        .filter(|(_, row)| {
            row["point"]
                .as_u64()
                .is_some_and(|point| point <= u64::from(score))
        })
        .last()
        .map(|(id, row)| {
            (
                id,
                row["battle_award"].as_u64().unwrap_or(50) as u32,
                row["k_value"].as_u64().unwrap_or(50) as u32,
            )
        })
        .unwrap_or((1, 50, 50))
}

pub(crate) fn finish(ctx: &Ctx<'_>, commander: Commander, req: Cs40003) -> Option<Reply<Sc40004>> {
    let state = ctx.player_state?;
    let data = ctx.gamedata?;
    let snapshot = ctx.snapshot?;
    let result = state.write(Some(commander.0), |doc| {
        if doc.exercise.fight_count == 0 {
            return Err(());
        }
        let rival = targets(doc)
            .into_iter()
            .find(|rival| rival.id == req.data)
            .ok_or(())?;
        let won = req.score.unwrap_or_default() > 1;
        let (old_rank, merit, k) = rank(data, doc.exercise.score);
        let progress = doc.exercise_npc.get_or_insert_with(Progress::default);
        progress.attacks += 1;
        progress.wins += u32::from(won);
        doc.exercise.fight_count -= 1;
        if won {
            let odds = (f64::from(rival.score) - f64::from(doc.exercise.score)) / 400.0;
            doc.exercise.score +=
                (f64::from(k) * (1.0 - 1.0 / (1.0 + 10_f64.powf(odds)))).round() as u32;
        }
        let new_rank = rank(data, doc.exercise.score).0;
        let mut drops = vec![Dropinfo {
            r#type: 1,
            id: MERIT,
            number: if won { merit } else { merit / 2 },
        }];
        for id in old_rank.max(progress.best_rank) + 1..=new_rank {
            if let Some(awards) = data
                .world_config("arena_data_rank", id)
                .and_then(|row| row["award_list"].as_array())
            {
                drops.extend(awards.iter().filter_map(|row| {
                    Some(Dropinfo {
                        r#type: row[0].as_u64()? as u32,
                        id: row[1].as_u64()? as u32,
                        number: row[2].as_u64()? as u32,
                    })
                }));
            }
        }
        progress.best_rank = progress.best_rank.max(new_rank);
        progress.generation += 1;
        let generation = progress.generation;
        let inventory = Inventory::starting(snapshot).ok_or(())?;
        let grants = drops
            .iter()
            .map(|drop| Drop {
                kind: DropKind::from_lua(drop.r#type),
                id: drop.id,
                count: u64::from(drop.number),
            })
            .collect::<Vec<_>>();
        let ledger = inventory
            .grant(&doc.inventory.clone().unwrap_or_default(), &grants)
            .map_err(|_| ())?;
        let roster = Roster::new(snapshot, ctx.grant, doc);
        let mvp = req
            .statistics
            .iter()
            .filter(|stat| roster.owned_ids().contains(&stat.ship_id))
            .max_by_key(|stat| stat.damage_cause)
            .map_or(0, |stat| stat.ship_id);
        let rival_levels: u32 = rival
            .main_ship_list
            .iter()
            .chain(&rival.vanguard_ship_list)
            .map(|ship| ship.level)
            .sum();
        let mut updates = Vec::new();
        let mut ship_exp_list = Vec::new();
        for (index, stat) in req.statistics.iter().enumerate() {
            if !roster.owned_ids().contains(&stat.ship_id) {
                continue;
            }
            let Some(source) = doc.trained_ship(stat.ship_id).or_else(|| {
                roster
                    .ship_bytes(stat.ship_id)
                    .and_then(|bytes| crate::login::snapshot::normalize_snapshot_ship(&bytes))
            }) else {
                continue;
            };
            let mut ship = Shipinfo::decode(source.as_slice()).map_err(|_| ())?;
            let exp = (rival_levels * 3 / 2 + 171)
                * if index == 0 { 3 } else { 2 }
                * if stat.ship_id == mvp { 2 } else { 1 }
                / if won { 2 } else { 4 };
            crate::fleet::naval_academy::add_ship_exp(&mut ship, exp, data).ok_or(())?;
            let mut wire = crate::wire::WireMessage::parse(&source).ok_or(())?;
            wire.set_varint(3, ship.level.into());
            wire.set_varint(4, ship.exp.into());
            updates.push((ship.id, wire.encode()));
            ship_exp_list.push(ShipExp {
                ship_id: ship.id,
                exp,
                intimacy: 10_000,
                energy: 0,
            });
        }
        doc.inventory = Some(ledger);
        doc.academy
            .get_or_insert_with(Default::default)
            .ship_updates
            .extend(updates);
        let target_list = redraw(ctx, doc, generation).ok_or(())?;
        crate::ship::meta_character::record_training(ctx, doc, |rule| {
            u32::from(rule["sub_type"].as_u64() == Some(27))
        });
        Ok::<_, ()>(
            Reply::from(Sc40004 {
                drop_info: drops,
                ship_exp_list,
                mvp,
                ..Default::default()
            })
            .with_push(
                18005,
                &Update {
                    score: doc.exercise.score,
                    rank: doc.exercise.rank,
                    target_list,
                },
            ),
        )
    })?;
    Some(result.unwrap_or_else(|_| {
        Sc40004 {
            result: 1,
            ..Default::default()
        }
        .into()
    }))
}

pub(crate) fn project(payload: &[u8], progress: &Progress) -> Option<Vec<u8>> {
    let mut wire = crate::wire::WireMessage::parse(payload)?;
    for (tag, count) in [(14, progress.attacks), (15, progress.wins)] {
        wire.set_varint(tag, wire.varint(tag).unwrap_or(0) + u64::from(count));
    }
    Some(wire.encode())
}
impl Progress {
    pub(crate) fn counters(&self) -> (u32, u32) {
        (self.attacks, self.wins)
    }
}
