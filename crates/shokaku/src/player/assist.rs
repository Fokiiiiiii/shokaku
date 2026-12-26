use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto,
};
use prost::Message;
use serde::Deserialize;

pub struct Request;
impl Packet for Request {
    const REQUEST: u16 = 12_301;
    const RESPONSE: u16 = 12_302;
    type Request = proto::Cs12301;
    type Response = proto::Sc12302;
}

#[derive(Deserialize)]
struct AssistShip {
    id: u32,
    template_id: u32,
    level: u32,
    #[serde(default)]
    equipment: Vec<u32>,
}

pub fn route(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs12301,
) -> Option<proto::Sc12302> {
    let key = match request.r#type {
        0 => "sham",
        1 => "guild",
        _ => return None,
    };
    let local = ctx.player_state.and_then(|state| {
        state
            .read(Some(commander.0), |doc| {
                if !request.id_list.contains(&doc.commander_id) {
                    return None;
                }
                let snapshot = ctx.snapshot?;
                let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
                let captain = doc
                    .main_tutorial
                    .as_ref()
                    .and_then(|p| p.secretaries.first())
                    .map(|entry| entry.ship_id)
                    .or_else(|| {
                        let profile = proto::Sc11003::decode(snapshot.payload(11003)?).ok()?;
                        Some(profile.character.first()?.key)
                    })?;
                let ship = roster.effective_ship(captain)?;
                Some((doc.commander_id, ship))
            })
            .flatten()
    });
    let ship_list = request
        .id_list
        .into_iter()
        .map(|id| {
            if let Some((_, ship)) = local.as_ref().filter(|(local_id, _)| *local_id == id) {
                return ship.clone();
            }
            configured_ship(ctx, key, id).unwrap_or_default()
        })
        .collect();
    Some(proto::Sc12302 { ship_list })
}

fn configured_ship(ctx: &Ctx<'_>, key: &str, commander: u32) -> Option<proto::Shipinfo> {
    let data = ctx.gamedata?;
    let row = data.world_config("player_assists", commander)?.get(key)?;
    let config = AssistShip::deserialize(row).ok()?;
    let stats = data.ship_statistics(config.template_id)?;
    if config.id == 0 || config.level == 0 {
        return None;
    }
    let mut equip_info_list = config
        .equipment
        .into_iter()
        .map(|id| proto::EquipskinInfo { id, skin_id: 0 })
        .collect();
    crate::ship::equipment_build_quick::fill_empty_slots(&mut equip_info_list);
    Some(proto::Shipinfo {
        id: config.id,
        template_id: config.template_id,
        level: config.level,
        max_level: config.level.max(100),
        skin_id: stats.skin_id.unwrap_or(0),
        equip_info_list,
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absent_assist_ships_return_one_empty_entry_per_commander() {
        let response = route(
            &crate::network::router::Ctx {
                player_state: None,
                grant: None,
                snapshot: None,
                gamedata: None,
                clock: &crate::network::router::FixedClock(0),
            },
            crate::network::router::Commander(1),
            proto::Cs12301 {
                r#type: 0,
                id_list: vec![5, 6],
            },
        )
        .unwrap();
        assert_eq!(response.ship_list.len(), 2);
    }
}
