use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto,
};
use prost::Message;

pub struct Visit;
impl Packet for Visit {
    const REQUEST: u16 = 19101;
    const RESPONSE: u16 = 19102;
    type Request = proto::Cs19101;
    type Response = proto::Sc19102;
}

pub fn visit(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs19101,
) -> Option<proto::Sc19102> {
    let dorm = match (request.user_id, ctx.player_state) {
        (0, _) => None,
        (target, Some(state)) => state
            .read(Some(commander.0), |doc| {
                if target == doc.commander_id {
                    return crate::backyard::dorm_state::read_snapshot(ctx, doc);
                }
                let friend = doc.friend_social.as_ref().is_some_and(|social| {
                    social.friends.iter().any(|bytes| {
                        proto::FriendInfo::decode(bytes.as_slice())
                            .is_ok_and(|profile| profile.id == target)
                    })
                }) || (doc.friend_social.is_none()
                    && ctx
                        .snapshot
                        .and_then(|snapshot| proto::Sc50000::decode(snapshot.payload(50000)?).ok())
                        .is_some_and(|social| {
                            social
                                .friend_list
                                .iter()
                                .any(|profile| profile.id == target)
                        }));
                if !friend {
                    return None;
                }
                proto::Sc19001::decode(
                    doc.local_peers
                        .get(&target)?
                        .backyard
                        .as_ref()?
                        .snapshot
                        .as_slice(),
                )
                .ok()
            })
            .flatten(),
        (target, None) => ctx.snapshot.and_then(|snapshot| {
            let profile = snapshot.authenticated_profile(commander.0)?;
            if target != profile.commander_id {
                return None;
            }
            proto::Sc19001::decode(snapshot.payload(19001)?).ok()
        }),
    };
    let Some(dorm) = dorm.filter(|dorm| dorm.lv > 0) else {
        return Some(proto::Sc19102::default());
    };
    Some(proto::Sc19102 {
        lv: dorm.lv,
        food: dorm.food,
        food_max_increase: dorm.food_max_increase,
        food_max_increase_count: dorm.food_max_increase_count,
        ship_list: dorm.ship_list,
        furniture_id_list: dorm.furniture_id_list,
        floor_num: dorm.floor_num,
        exp_pos: dorm.exp_pos,
        furniture_put_list: dorm.furniture_put_list,
        name: dorm.name,
    })
}
