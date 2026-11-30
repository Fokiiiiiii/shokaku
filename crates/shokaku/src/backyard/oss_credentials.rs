use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto,
};

const RESULT_OK: u32 = 0;
const RESULT_FAILED: u32 = 1;
pub struct Oss;
impl Packet for Oss {
    const REQUEST: u16 = 19103;
    const RESPONSE: u16 = 19104;
    type Request = proto::Cs19103;
    type Response = proto::Sc19104;
}
pub fn oss(
    _ctx: &Ctx<'_>,
    _commander: Commander,
    request: proto::Cs19103,
) -> Option<proto::Sc19104> {
    let access_id = std::env::var("SHOKAKU_OSS_ACCESS_ID").unwrap_or_default();
    let access_secret = std::env::var("SHOKAKU_OSS_ACCESS_SECRET").unwrap_or_default();
    let security_token = std::env::var("SHOKAKU_OSS_SECURITY_TOKEN").unwrap_or_default();
    let expire_time = std::env::var("SHOKAKU_OSS_EXPIRE_TIME")
        .ok()
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or_default();
    let ready = request.typ == 0;
    Some(proto::Sc19104 {
        result: if ready { RESULT_OK } else { RESULT_FAILED },
        access_id,
        access_secret,
        expire_time,
        security_token,
    })
}
