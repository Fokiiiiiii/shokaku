use crate::{
    inventory::ledger::{Cost, Drop, DropKind, Inventory, Ledger},
    network::router::{Commander, Ctx, Router},
    proto::{Cs26122, Cs26124, Cs26128, Sc26120, Sc26123, Sc26125, Sc26129},
};
use prost::Message;

const PRICES: [(u32, u64); 3] = [(0, 800), (5, 1200), (10, 2000)];

pub struct Weekly;
pub struct Exchange;
pub struct First;
macro_rules! packet {
    ($name:ident, $req:ty, $res:ty, $a:literal, $b:literal) => {
        impl crate::packet::Packet for $name {
            const REQUEST: u16 = $a;
            const RESPONSE: u16 = $b;
            type Request = $req;
            type Response = $res;
        }
    };
}
packet!(Weekly, Cs26122, Sc26123, 26122, 26123);
packet!(Exchange, Cs26124, Sc26125, 26124, 26125);
packet!(First, Cs26128, Sc26129, 26128, 26129);

pub fn week(now: u32, region: &str) -> u64 {
    (crate::meowfficer::economy::day(now, region) + 3) / 7
}

pub fn refresh(push: &mut Sc26120, old: Option<u64>, now: u32, region: &str) {
    if old.is_some_and(|value| value != week(now, region)) {
        push.weekly_free = 0;
        push.pay_coin_count = 0;
    }
}

#[derive(Clone, Copy)]
enum Action {
    Weekly,
    First,
    Exchange(u32),
}

#[cfg(test)]
fn apply(
    inv: &Inventory,
    ledger: &Ledger,
    push: &mut Sc26120,
    action: Action,
    max: u32,
    initial: u32,
) -> Result<Ledger, ()> {
    apply_prices(inv, ledger, push, action, max, initial, &PRICES)
}

fn prices(value: &serde_json::Value) -> Option<Vec<(u32, u64)>> {
    let mut result = Vec::new();
    for pair in crate::player::gamedata::list_entries(value).ok()? {
        let threshold =
            u32::try_from(crate::player::gamedata::list_entry(pair, 0)?.as_u64()?).ok()?;
        let price = crate::player::gamedata::list_entry(pair, 1)?.as_u64()?;
        if price == 0 {
            return None;
        }
        result.push((threshold, price));
    }
    result.sort_unstable_by_key(|pair| pair.0);
    if result.first()?.0 != 0 || result.windows(2).any(|w| w[0].0 == w[1].0) {
        return None;
    }
    Some(result)
}

fn apply_prices(
    inv: &Inventory,
    ledger: &Ledger,
    push: &mut Sc26120,
    action: Action,
    max: u32,
    initial: u32,
    prices: &[(u32, u64)],
) -> Result<Ledger, ()> {
    let current = inv.effective(ledger).balance(DropKind::Resource, 11);
    let remaining = u64::from(max).saturating_sub(current);
    let (amount, cost) = match action {
        Action::Weekly if push.weekly_free == 0 => (u64::from(initial).min(remaining), 0),
        Action::First if push.first_enter == 0 => (u64::from(initial).min(remaining), 0),
        Action::Exchange(n) if n > 0 && u64::from(n) <= remaining => {
            let end = push.pay_coin_count.checked_add(n).ok_or(())?;
            let cost = (push.pay_coin_count..end)
                .map(|i| {
                    prices
                        .iter()
                        .rev()
                        .find(|(threshold, _)| i >= *threshold)
                        .unwrap()
                        .1
                })
                .try_fold(0u64, u64::checked_add)
                .ok_or(())?;
            (u64::from(n), cost)
        }
        _ => return Err(()),
    };
    let spent = if cost == 0 {
        ledger.clone()
    } else {
        inv.spend(
            ledger,
            &[Cost {
                kind: DropKind::Resource,
                id: 1,
                count: cost,
            }],
        )
        .map_err(|_| ())?
    };
    let next = if amount == 0 {
        spent
    } else {
        inv.grant(
            &spent,
            &[Drop {
                kind: DropKind::Resource,
                id: 11,
                count: amount,
            }],
        )
        .map_err(|_| ())?
    };
    match action {
        Action::Weekly => push.weekly_free = 1,
        Action::First => push.first_enter = 1,
        Action::Exchange(n) => push.pay_coin_count += n,
    }
    Ok(next)
}

fn run(ctx: &Ctx<'_>, commander: Commander, action: Action) -> Option<u32> {
    let snapshot = ctx.snapshot?;
    let inv = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    let initial_push = snapshot.payload(26120)?;
    let data = ctx.gamedata?;
    let max = u32::try_from(data.gameset("game_coin_max")?.key_value).ok()?;
    let initial = u32::try_from(data.gameset("game_coin_initial")?.key_value).ok()?;
    let configured_prices = match data
        .gameset("game_coin_gold")
        .and_then(|entry| entry.description.as_ref())
    {
        Some(value) => Some(prices(value)?),
        None => None,
    };
    let configured_prices = configured_prices.as_deref().unwrap_or(&PRICES);
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut push = Sc26120::decode(doc.game_room_push.as_deref().unwrap_or(initial_push))
            .map_err(|_| ())?;
        let now = ctx.clock.unix_seconds();
        refresh(&mut push, doc.game_room_coin_week, now, &doc.region);
        let ledger = apply_prices(
            &inv,
            &doc.inventory.clone().unwrap_or_default(),
            &mut push,
            action,
            max,
            initial,
            configured_prices,
        )?;
        doc.inventory = Some(ledger);
        doc.game_room_push = Some(push.encode_to_vec());
        doc.game_room_coin_week = Some(week(now, &doc.region));
        Ok::<_, ()>(())
    })?;
    Some(u32::from(result.is_err()))
}

fn weekly(ctx: &Ctx<'_>, commander: Commander, request: Cs26122) -> Option<Sc26123> {
    Some(Sc26123 {
        result: if request.r#type == 0 {
            run(ctx, commander, Action::Weekly)?
        } else {
            1
        },
    })
}
fn first(ctx: &Ctx<'_>, commander: Commander, request: Cs26128) -> Option<Sc26129> {
    Some(Sc26129 {
        result: if request.r#type == 0 {
            run(ctx, commander, Action::First)?
        } else {
            1
        },
    })
}
fn exchange(ctx: &Ctx<'_>, commander: Commander, request: Cs26124) -> Option<Sc26125> {
    Some(Sc26125 {
        result: run(ctx, commander, Action::Exchange(request.times))?,
    })
}
pub fn router(router: Router) -> Router {
    router
        .authed::<Weekly, _>(weekly)
        .authed::<First, _>(first)
        .authed::<Exchange, _>(exchange)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proto::{Resource, Sc11003, Sc15001};

    fn inventory(gold: u32, coins: u32) -> Inventory {
        let player = Sc11003 {
            resource_list: vec![
                Resource {
                    r#type: 1,
                    num: gold,
                },
                Resource {
                    r#type: 11,
                    num: coins,
                },
            ],
            ..Default::default()
        };
        Inventory::from_login(&player.encode_to_vec(), &Sc15001::default().encode_to_vec()).unwrap()
    }

    #[test]
    fn game_room_coin_claims_are_capped_and_single_use() {
        let inv = inventory(0, 35);
        let mut push = Sc26120::default();
        let ledger = apply(&inv, &Ledger::default(), &mut push, Action::First, 40, 10).unwrap();
        assert_eq!(inv.effective(&ledger).balance(DropKind::Resource, 11), 40);
        assert!(apply(&inv, &ledger, &mut push, Action::First, 40, 10).is_err());
        let ledger = apply(&inv, &ledger, &mut push, Action::Weekly, 40, 10).unwrap();
        assert_eq!(inv.effective(&ledger).balance(DropKind::Resource, 11), 40);
        assert!(apply(&inv, &ledger, &mut push, Action::Weekly, 40, 10).is_err());
    }

    #[test]
    fn game_room_coin_exchange_prices_and_atomic_failure() {
        let inv = inventory(10000, 0);
        let mut push = Sc26120 {
            pay_coin_count: 4,
            ..Default::default()
        };
        let ledger = apply(
            &inv,
            &Ledger::default(),
            &mut push,
            Action::Exchange(3),
            40,
            10,
        )
        .unwrap();
        assert_eq!(inv.effective(&ledger).balance(DropKind::Resource, 1), 6800);
        assert_eq!(inv.effective(&ledger).balance(DropKind::Resource, 11), 3);
        assert_eq!(push.pay_coin_count, 7);
        let before = push.clone();
        assert!(apply(&inv, &ledger, &mut push, Action::Exchange(40), 40, 10).is_err());
        assert!(apply(&inv, &ledger, &mut push, Action::Exchange(10), 40, 10).is_err());
        assert_eq!(push, before);
    }

    #[test]
    fn exchange_uses_configured_tiers_and_rejects_invalid_tables() {
        let table = serde_json::json!({"1":{"1":0,"2":100},"2":{"1":5,"2":250}});
        let prices = prices(&table).unwrap();
        let inv = inventory(10000, 0);
        let mut push = Sc26120 {
            pay_coin_count: 4,
            ..Default::default()
        };
        let ledger = apply_prices(
            &inv,
            &Ledger::default(),
            &mut push,
            Action::Exchange(3),
            40,
            10,
            &prices,
        )
        .unwrap();
        assert_eq!(inv.effective(&ledger).balance(DropKind::Resource, 1), 9400);
        assert_eq!(push.pay_coin_count, 7);
        assert!(super::prices(&serde_json::json!({"1":{"1":1,"2":100}})).is_none());
        assert!(
            super::prices(&serde_json::json!({"1":{"1":0,"2":100},"2":{"1":0,"2":200}})).is_none()
        );
    }

    #[test]
    fn game_room_coin_week_resets_in_server_timezone() {
        let boundary = 1_704_034_800;
        assert_eq!(week(boundary - 1, "JP") + 1, week(boundary, "JP"));
        let mut push = Sc26120 {
            weekly_free: 1,
            pay_coin_count: 9,
            first_enter: 1,
            ..Default::default()
        };
        refresh(&mut push, Some(week(boundary - 1, "JP")), boundary, "JP");
        assert_eq!(
            (push.weekly_free, push.pay_coin_count, push.first_enter),
            (0, 0, 1)
        );
    }
}
