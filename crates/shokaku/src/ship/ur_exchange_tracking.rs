use crate::{
    network::router::{Commander, Ctx},
    network::tracking_packets::Empty,
    packet::Packet,
};
use prost::Message;

#[derive(Clone, PartialEq, Message, serde::Serialize)]
pub struct Request {
    #[prost(uint32, required, tag = "1")]
    pub track_typ: u32,
    #[prost(uint32, required, tag = "2")]
    pub ship_tid: u32,
    #[prost(uint32, required, tag = "3")]
    pub from: u32,
}

impl crate::packet::Required for Request {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

pub struct Track;

impl Packet for Track {
    const REQUEST: u16 = 11212;
    const RESPONSE: u16 = 0;
    type Request = Request;
    type Response = Empty;
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, request: Option<Request>) {
    if let Some(request) = request {
        crate::network::tracking_packets::record(ctx, commander, Track::REQUEST, &request);
    }
}
