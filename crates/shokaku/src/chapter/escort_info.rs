use crate::{network::router::Commander, packet::Packet, proto::*};
pub struct EscortInfo;
impl Packet for EscortInfo {
    const REQUEST: u16 = 13301;
    const RESPONSE: u16 = 13302;
    type Request = Cs13301;
    type Response = Sc13302;
}
pub fn escort_info(
    _ctx: &crate::network::router::Ctx<'_>,
    _commander: Commander,
    _request: Cs13301,
) -> Option<Sc13302> {
    Some(Sc13302::default())
}
