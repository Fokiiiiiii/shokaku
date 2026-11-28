use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::*,
};
use prost::Message;
use std::collections::BTreeSet;

pub struct Coloring;
impl Packet for Coloring {
    const REQUEST: u16 = 26008;
    const RESPONSE: u16 = 26001;
    type Request = Cs26008;
    type Response = Sc26001;
}

pub struct Summary;
impl Packet for Summary {
    const REQUEST: u16 = 26021;
    const RESPONSE: u16 = 26022;
    type Request = Cs26021;
    type Response = Sc26022;
}

pub struct BossPage;
impl Packet for BossPage {
    const REQUEST: u16 = 26031;
    const RESPONSE: u16 = 26032;
    type Request = Cs26031;
    type Response = Sc26032;
}

pub struct NewServerShop;
impl Packet for NewServerShop {
    const REQUEST: u16 = 26041;
    const RESPONSE: u16 = 26042;
    type Request = Cs26041;
    type Response = Sc26042;
}

pub fn coloring(ctx: &Ctx<'_>, commander: Commander, request: Cs26008) -> Option<Sc26001> {
    let data = ctx.gamedata;
    let pictures = data
        .and_then(|data| super::coloring_award::pictures(data, request.act_id))
        .map(|pictures| pictures.map(|(id, _)| id).collect::<Vec<_>>())
        .unwrap_or_default();
    let now = ctx.clock.unix_seconds();
    let (id, cell_list, award_list, start_time) =
        ctx.player_state?.read(Some(commander.0), |doc| {
            let awards = super::coloring_packets::awarded(doc, request.act_id);
            let id = pictures
                .iter()
                .find(|&&id| !awards.iter().any(|award| award.id == id))
                .or_else(|| pictures.last())
                .copied()
                .unwrap_or_default();
            let cells = super::coloring_packets::current_cells(doc, request.act_id, id);
            let start = data
                .and_then(|data| data.activity_template(request.act_id))
                .and_then(|template| super::operations::activity_start(template, &doc.region))
                .unwrap_or(now);
            (id, cells, awards, start)
        })?;
    Some(Sc26001 {
        id,
        cell_list,
        color_list: Vec::new(),
        award_list,
        start_time,
    })
}

pub fn summary(ctx: &Ctx<'_>, _commander: Commander, _request: Cs26021) -> Option<Sc26022> {
    let snapshot = ctx.snapshot?;
    Sc11003::decode(snapshot.payload(11003)?).ok()?;
    let ships = Sc12001::decode(snapshot.payload(12001)?).ok()?.shiplist;
    let mut marry_number = 0;
    let mut first_lady: Option<&Shipinfo> = None;
    let mut ship_num_120 = 0;
    let mut ship_num_125 = 0;
    let mut love200_num = 0;
    let mut skin_ids = BTreeSet::new();
    for ship in &ships {
        if ship.propose != 0 {
            marry_number += 1;
            if first_lady.is_none_or(|current| ship.propose < current.propose) {
                first_lady = Some(ship);
            }
        }
        ship_num_120 += u32::from(ship.level >= 120);
        ship_num_125 += u32::from(ship.level >= 125);
        love200_num += u32::from(ship.intimacy >= 20_000);
        if ship.skin_id != 0 {
            skin_ids.insert(ship.skin_id);
        }
    }
    let mut reply = Sc26022 {
        result: 0,
        register_date: 0,
        guild_name: String::new(),
        chapter_id: 0,
        marry_number,
        medal_number: 0,
        furniture_number: 0,
        furniture_worth: 0,
        character_id: 0,
        first_lady_id: 0,
        first_lady_name: String::new(),
        first_lady_time: 0,
        first_online: 0,
        world_max_task: 0,
        collect_num: 0,
        combat: 0,
        ship_num_total: ships.len().min(u32::MAX as usize) as u32,
        ship_num_120,
        ship_num_125,
        love200_num,
        skin_num: skin_ids.len().min(u32::MAX as usize) as u32,
        skin_ship_num: skin_ids.len().min(u32::MAX as usize) as u32,
    };
    if let Some(ship) = first_lady {
        reply.first_lady_id = ship.template_id;
        reply.first_lady_name = ship.name.clone().unwrap_or_default();
        reply.first_lady_time = ship.propose;
    }
    Some(reply)
}

pub fn boss_page(_ctx: &Ctx<'_>, _commander: Commander, _request: Cs26031) -> Option<Sc26032> {
    Some(Sc26032 {
        result: 0,
        boss_hp: 10_000,
        milestones: Vec::new(),
        death: 0,
    })
}

pub fn new_server_shop(ctx: &Ctx<'_>, _commander: Commander, _request: Cs26041) -> Option<Sc26042> {
    Some(Sc26042 {
        result: 0,
        start_time: ctx.clock.unix_seconds(),
        stop_time: ctx.clock.unix_seconds(),
        goods: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boss_page_returns_initial_page_state() {
        let ctx = Ctx {
            player_state: None,
            grant: None,
            snapshot: None,
            gamedata: None,
            clock: &crate::network::router::FixedClock(123),
        };
        let reply = boss_page(&ctx, Commander(1), Cs26031 { act_id: 1 }).unwrap();
        assert_eq!(reply.result, 0);
        assert_eq!(reply.boss_hp, 10_000);
    }
}
