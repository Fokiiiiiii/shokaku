use crate::{
    login::roster::Roster,
    network::router::{Commander, Ctx},
    packet::Packet,
    proto,
};
use prost::Message;

const INVALID: u32 = 1;

pub struct Skin;
impl Packet for Skin {
    const REQUEST: u16 = 11714;
    const RESPONSE: u16 = 11715;
    type Request = proto::Cs11714;
    type Response = proto::Sc11715;
}

pub fn route(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs11714,
) -> Option<proto::Sc11715> {
    let result = (|| {
        let data = ctx.gamedata?;
        let snapshot = ctx.snapshot?;
        let state = ctx.player_state?;
        let collection = snapshot
            .payload(17001)
            .and_then(|bytes| proto::Sc17001::decode(bytes).ok())
            .unwrap_or_default();
        let skin = data.skin(request.skin_id)?;
        let group = data.ship_group(request.group_id);
        let shared = group
            .and_then(|g| g.share_group_id.clone())
            .and_then(|v| crate::player::gamedata::value_entries_from(v).ok())
            .is_some_and(|v| {
                v.iter()
                    .any(|id| id.as_u64() == Some(u64::from(skin.ship_group)))
            });
        let is_shared = skin.ship_group != request.group_id;
        if is_shared && !shared {
            return None;
        }
        if !is_shared
            && skin.time.as_ref().is_some_and(|v| {
                (v.as_array().is_some_and(|items| !items.is_empty())
                    || v.as_object().is_some_and(|items| !items.is_empty()))
                    && crate::island::config::timestamp(
                        v.clone(),
                        crate::social::instagram_data::anchor(ctx),
                    )
                    .is_none_or(|start| start >= ctx.clock.unix_seconds())
            })
        {
            return None;
        }
        let ship = collection
            .ship_info_list
            .iter()
            .find(|s| s.id == skin.ship_group);
        let grant_ship = ctx.grant.and_then(|grant| {
            grant.ships.iter().find(|ship| {
                data.ship_template(ship.template_id)
                    .is_some_and(|template| template.group_type == skin.ship_group)
            })
        });
        let kind = skin.skin_type.unwrap_or(0);
        if kind == 3 || (is_shared && kind == 2) {
            return None;
        }
        if !is_shared
            && skin
                .no_showing
                .as_ref()
                .is_some_and(|v| v.as_str() == Some("1") || v.as_u64() == Some(1))
        {
            return None;
        }
        let success = state.write(Some(commander.0), |doc| {
            let roster = Roster::new(snapshot, ctx.grant, doc);
            let owned = roster
                .owned_skin_ids(ctx.clock.unix_seconds())
                .unwrap_or_default()
                .contains(&request.skin_id);
            let roster_ship = roster.ships().find(|ship| {
                data.ship_template(ship.template_id)
                    .is_some_and(|template| template.group_type == skin.ship_group)
            });
            let available = match kind {
                -1 => ship.is_some() || grant_ship.is_some() || roster_ship.is_some(),
                1 => {
                    ship.is_some_and(|s| s.marry_flag == 1)
                        || grant_ship.is_some_and(|s| s.propose == 1)
                        || roster_ship.is_some_and(|s| s.proposed)
                }
                2 => {
                    collection.transform_list.contains(&skin.ship_group)
                        || roster.owned_ids().iter().any(|&id| {
                            roster.effective_ship(id).is_some_and(|ship| {
                                data.ship_template(ship.template_id)
                                    .is_some_and(|template| template.group_type == skin.ship_group)
                                    && crate::ship::skin::remoulded(data, skin.ship_group, &ship)
                            })
                        })
                }
                _ => owned,
            };
            if !available {
                return Err(());
            }
            let chat = doc
                .instagram_chat
                .as_mut()
                .and_then(|c| c.groups.get_mut(&request.group_id))
                .ok_or(())?;
            chat.skin_id = request.skin_id;
            Ok::<_, ()>(())
        })?;
        Some(success.is_ok())
    })();
    Some(proto::Sc11715 {
        result: if result == Some(true) { 0 } else { INVALID },
    })
}
