use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto,
};
use serde_json::Value;

const SHOP_LEVEL: u32 = 1;
const DAILY_RESET_SECONDS: u32 = 86_400;
const UTC_ANCHOR_SECONDS: u32 = 0;
const FULL_PRICE_PERCENT: u32 = 100;

pub struct ShopStreet;

impl Packet for ShopStreet {
    const REQUEST: u16 = 22101;
    const RESPONSE: u16 = 22102;
    type Request = proto::Cs22101;
    type Response = proto::Sc22102;
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, req: proto::Cs22101) -> Option<proto::Sc22102> {
    if req.r#type != 0 {
        return None;
    }
    let data = ctx.gamedata?;
    let settings = data.shopping_street(SHOP_LEVEL)?;
    let goods_count = usize::try_from(settings.get("goods_num")?.as_u64()?).ok()?;
    if goods_count == 0 || goods_count > 100 {
        return None;
    }
    let now = ctx.clock.unix_seconds();
    let day = now.saturating_sub(UTC_ANCHOR_SECONDS) / DAILY_RESET_SECONDS;
    let mut candidates: Vec<_> = data
        .shop_templates()
        .filter_map(|(id, row)| {
            (row.get("genre")?.as_str()? == "shopping_street"
                && row.get("time")?.as_str()? == "always")
                .then_some((
                    *id,
                    row.get("discount")
                        .and_then(Value::as_u64)
                        .and_then(|value| u32::try_from(value).ok())
                        .filter(|discount| *discount != 0)
                        .unwrap_or(FULL_PRICE_PERCENT),
                ))
        })
        .collect();
    if candidates.len() < goods_count {
        return None;
    }
    let seed = ((commander.0 as u64) << 32) | day as u64;
    shuffle(&mut candidates, seed);
    let next_flash_time = day
        .saturating_add(1)
        .saturating_mul(DAILY_RESET_SECONDS)
        .saturating_add(UTC_ANCHOR_SECONDS);
    Some(proto::Sc22102 {
        street: proto::Shoppingstreet {
            lv: SHOP_LEVEL,
            next_flash_time,
            lv_up_time: 0,
            goods_list: candidates
                .into_iter()
                .take(goods_count)
                .map(|(goods_id, discount)| proto::Streetgoods {
                    goods_id,
                    discount,
                    buy_count: 1,
                })
                .collect(),
            flash_count: 0,
        },
    })
}

fn shuffle<T>(values: &mut [T], seed: u64) {
    let mut state = seed.wrapping_add(0x9e3779b97f4a7c15);
    for index in (1..values.len()).rev() {
        state ^= state >> 12;
        state ^= state << 25;
        state ^= state >> 27;
        let upper = index as u64 + 1;
        let zone = u64::MAX - (u64::MAX % upper);
        let mut random = state.wrapping_mul(0x2545f4914f6cdd1d);
        while random >= zone {
            state ^= state >> 12;
            state ^= state << 25;
            state ^= state >> 27;
            random = state.wrapping_mul(0x2545f4914f6cdd1d);
        }
        values.swap(index, (random % upper) as usize);
    }
}

#[cfg(test)]
mod tests {
    use super::shuffle;

    #[test]
    fn daily_stock_shuffle_is_repeatable_and_without_replacement() {
        let mut first = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
        let mut second = first.clone();
        shuffle(&mut first, 1234);
        shuffle(&mut second, 1234);
        assert_eq!(first, second);
        first.sort_unstable();
        assert_eq!(first, (1..=10).collect::<Vec<_>>());
    }
}
