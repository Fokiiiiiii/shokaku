use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto,
};
use prost::Message;

pub struct Themes;
impl Packet for Themes {
    const REQUEST: u16 = 19018;
    const RESPONSE: u16 = 19019;
    type Request = proto::Cs19018;
    type Response = proto::Sc19019;
}

pub struct Visitor;
impl Packet for Visitor {
    const REQUEST: u16 = 19024;
    const RESPONSE: u16 = 19025;
    type Request = proto::Cs19024;
    type Response = proto::Sc19025;
}

pub fn themes(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs19018,
) -> Option<proto::Sc19019> {
    let themes = ctx.player_state?.read(Some(commander.0), |doc| {
        doc.theme_lists
            .as_ref()
            .map(|state| {
                state
                    .custom
                    .values()
                    .filter_map(|bytes| proto::Dormtheme::decode(bytes.as_slice()).ok())
                    .filter(|theme| request.id == 0 || theme.pos == request.id)
                    .collect()
            })
            .unwrap_or_default()
    })?;
    Some(proto::Sc19019 { theme_list: themes })
}

pub fn visitor(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs19024,
) -> Option<proto::Sc19025> {
    if request.r#type != 0 {
        return None;
    }
    let dorm = match ctx.player_state {
        Some(state) => state.read(Some(commander.0), |doc| {
            crate::backyard::dorm_state::read_snapshot(ctx, doc)
        })??,
        None => proto::Sc19001::decode(ctx.snapshot?.payload(19001)?).ok()?,
    };
    Some(proto::Sc19025 {
        furniture_put_list: dorm.furniture_put_list,
        visitor: None,
    })
}
