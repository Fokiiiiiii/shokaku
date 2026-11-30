use crate::{network::router::Commander, packet::Packet, proto::*};
pub struct ChapterDropShips;
impl Packet for ChapterDropShips {
    const REQUEST: u16 = 13109;
    const RESPONSE: u16 = 13110;
    type Request = Cs13109;
    type Response = Sc13110;
}
pub fn chapter_drop_ships(
    ctx: &crate::network::router::Ctx<'_>,
    commander: Commander,
    request: Cs13109,
) -> Option<Sc13110> {
    let drop_ship_list = ctx
        .player_state
        .and_then(|state| {
            state.read(Some(commander.0), |doc| {
                doc.chapter_dropped_ships
                    .get(&request.id)
                    .into_iter()
                    .flatten()
                    .copied()
                    .collect()
            })
        })
        .unwrap_or_default();
    Some(Sc13110 { drop_ship_list })
}
