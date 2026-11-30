use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto,
};

const MEDAL_SHOP_REFRESH_TIME: u32 = 0;

pub struct MedalShop;
impl Packet for MedalShop {
    const REQUEST: u16 = 16106;
    const RESPONSE: u16 = 16107;
    type Request = proto::Cs16106;
    type Response = proto::Sc16107;
}
pub fn medal_shop(
    ctx: &Ctx<'_>,
    _commander: Commander,
    req: proto::Cs16106,
) -> Option<proto::Sc16107> {
    if req.r#type != 0 {
        return None;
    }
    let data = ctx.gamedata?;
    medal_shop_response(req, data.medal_goods().map(|(id, _)| *id))
}

fn medal_shop_response(
    req: proto::Cs16106,
    ids: impl Iterator<Item = u32>,
) -> Option<proto::Sc16107> {
    if req.r#type != 0 {
        return None;
    }
    let good_list = ids
        .enumerate()
        .map(|(index, id)| proto::GoodsInfo {
            id,
            count: 0,
            index: index as u32 + 1,
        })
        .collect::<Vec<_>>();
    if good_list.is_empty() || good_list.iter().any(|good| good.id == 0) {
        return None;
    }
    Some(proto::Sc16107 {
        result: 0,
        item_flash_time: MEDAL_SHOP_REFRESH_TIME,
        good_list,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn medal_shop_returns_configured_goods_in_order_with_zero_purchase_counts() {
        assert_eq!(
            medal_shop_response(proto::Cs16106 { r#type: 0 }, [4, 9].into_iter()),
            Some(proto::Sc16107 {
                result: 0,
                item_flash_time: MEDAL_SHOP_REFRESH_TIME,
                good_list: vec![
                    proto::GoodsInfo {
                        id: 4,
                        count: 0,
                        index: 1,
                    },
                    proto::GoodsInfo {
                        id: 9,
                        count: 0,
                        index: 2,
                    },
                ],
            })
        );
        assert!(medal_shop_response(proto::Cs16106 { r#type: 1 }, [4].into_iter()).is_none());
    }
}
