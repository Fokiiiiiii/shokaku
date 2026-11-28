use prost::Message;
use shokaku_core::proto::{Cs13009, Sc13002, Sc13010};

pub struct Flush;
impl crate::packet::Packet for Flush {
    const REQUEST: u16 = 13009;
    const RESPONSE: u16 = 13010;
    type Request = Cs13009;
    type Response = Sc13010;
}

pub fn route(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: Cs13009,
) -> Option<Sc13010> {
    if request.r#type != 0 {
        return Some(Sc13010 {
            result: 1,
            collection_list: Vec::new(),
        });
    }
    let snapshot = ctx.snapshot?;
    let response = Sc13002::decode(snapshot.payload(13002)?).ok()?;
    let list = ctx.player_state?.read(Some(commander.0), |doc| {
        crate::operations::commission_start::project(
            &response.encode_to_vec(),
            &doc.commission_starts,
            &doc.commission_cancellations,
            &doc.commission_finished,
            &doc.commission_offers,
        )
    })??;
    let projected = Sc13002::decode(list.as_slice()).ok()?;
    Some(Sc13010 {
        result: 0,
        collection_list: projected.collection_list,
    })
}
