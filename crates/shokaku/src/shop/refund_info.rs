use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{Cs11023, RefundShopinfo, Sc11003, Sc11024},
};
use prost::Message;

pub struct RefundInfo;
impl Packet for RefundInfo {
    const REQUEST: u16 = 11023;
    const RESPONSE: u16 = 11024;
    type Request = Cs11023;
    type Response = Sc11024;
}

fn response(kind: u32, refunds: Vec<RefundShopinfo>) -> Sc11024 {
    if kind == 1 {
        Sc11024 {
            result: 0,
            shop_info: refunds,
        }
    } else {
        Sc11024 {
            result: 1,
            shop_info: Vec::new(),
        }
    }
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, request: Cs11023) -> Option<Sc11024> {
    let snapshot = ctx.snapshot?;
    snapshot.authenticated_profile(commander.0)?;
    let player = Sc11003::decode(snapshot.payload(11003)?).ok()?;
    Some(response(request.r#type, player.refund_shop_info_list))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refund_info_preserves_each_snapshot_record_and_rejects_unknown_type() {
        let entries = vec![RefundShopinfo {
            shop_id: 42,
            buy_time: 100,
            refund_time: 200,
        }];
        let reply = response(1, entries.clone());
        assert_eq!(reply.result, 0);
        assert_eq!(reply.shop_info, entries);
        let invalid = response(2, entries);
        assert_eq!(invalid.result, 1);
        assert!(invalid.shop_info.is_empty());
    }
}
