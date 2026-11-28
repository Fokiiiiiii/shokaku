use crate::player::gamedata::{list_entries, list_entry};
use crate::{
    inventory::ledger::{Cost, Drop, DropKind, Inventory, Ledger},
    network::router::{Commander, Ctx},
    proto::{Cs26126, Dropinfo, Gameroom, Sc26120, Sc26127},
};
use prost::Message;
use serde_json::Value;

pub struct Settlement;
impl crate::packet::Packet for Settlement {
    const REQUEST: u16 = 26126;
    const RESPONSE: u16 = 26127;
    type Request = Cs26126;
    type Response = Sc26127;
}

pub fn month(now: u32, region: &str) -> u32 {
    let offset = match region {
        "JP" | "KR" => 9 * 3600,
        "CN" | "TW" => 8 * 3600,
        _ => 0,
    };
    let mut days = (u64::from(now) + offset) / 86400;
    let mut year = 1970u32;
    loop {
        let leap =
            year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
        let length = if leap { 366 } else { 365 };
        if days < length {
            break;
        }
        days -= length;
        year += 1;
    }
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    let lengths = [
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    let mut m = 0;
    for length in lengths {
        if days < length {
            break;
        }
        days -= length;
        m += 1;
    }
    year * 12 + m
}

fn unlocked(room: &Value, now: u32, region: &str) -> Option<bool> {
    let unlock_time = room.get("unlock_time")?;
    let date = list_entry(unlock_time, 0)?;
    let time = list_entry(unlock_time, 1)?;
    let year = list_entry(date, 0)?.as_u64()?;
    let month = list_entry(date, 1)?.as_u64()?;
    let day = list_entry(date, 2)?.as_u64()?;
    let hour = list_entry(time, 0)?.as_u64()?;
    let minute = list_entry(time, 1)?.as_u64()?;
    let second = list_entry(time, 2)?.as_u64()?;
    if !(1970..=2106).contains(&year)
        || !(1..=12).contains(&month)
        || hour > 23
        || minute > 59
        || second > 59
    {
        return None;
    }
    let leap = |y: u64| y.is_multiple_of(4) && (!y.is_multiple_of(100) || y.is_multiple_of(400));
    let lengths = [
        31,
        if leap(year) { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    if day == 0 || day > lengths[(month - 1) as usize] {
        return None;
    }
    let days: u64 = (1970..year)
        .map(|y| if leap(y) { 366 } else { 365 })
        .sum::<u64>()
        + lengths[..(month - 1) as usize].iter().sum::<u64>()
        + day
        - 1;
    let offset = match region {
        "JP" | "KR" => 9 * 3600,
        "CN" | "TW" => 8 * 3600,
        _ => 0,
    };
    Some(u64::from(now) + offset > days * 86400 + hour * 3600 + minute * 60 + second)
}

fn reward(room: &Value, request: &Cs26126) -> Option<u32> {
    let max = room.get("coin_max")?.as_u64()?;
    if request.times == 0 || u64::from(request.times) > max {
        return None;
    }
    let tiers = list_entries(room.get("add_num")?).ok()?;
    let mut best = None;
    for tier in tiers {
        let threshold = list_entry(tier, 0)?.as_u64()?;
        let factor = list_entry(tier, 1)?.as_f64()?;
        if threshold <= u64::from(request.score) && best.is_none_or(|(score, _)| threshold > score)
        {
            best = Some((threshold, factor));
        }
    }
    let base = room.get("add_base")?.as_u64()?;
    let factor = best?.1;
    let result = (base as f64 * factor).round() * f64::from(request.times);
    (result.is_finite() && result >= 1.0 && result <= f64::from(u32::MAX)).then_some(result as u32)
}

fn settle(
    inv: &Inventory,
    ledger: &Ledger,
    push: &mut Sc26120,
    request: &Cs26126,
    room: &Value,
    monthly_max: u32,
    total_max: u32,
) -> Result<(Ledger, u32), ()> {
    if room.get("add_type").and_then(Value::as_u64) != Some(12) {
        return Err(());
    }
    let amount = reward(room, request).ok_or(())?;
    let current = inv.effective(ledger).balance(DropKind::Resource, 12);
    let amount = u64::from(amount)
        .min(u64::from(monthly_max.saturating_sub(push.monthly_ticket)))
        .min(u64::from(total_max).saturating_sub(current));
    if amount == 0 {
        return Err(());
    }
    let spent = inv
        .spend(
            ledger,
            &[Cost {
                kind: DropKind::Resource,
                id: 11,
                count: u64::from(request.times),
            }],
        )
        .map_err(|_| ())?;
    let next = inv
        .grant(
            &spent,
            &[Drop {
                kind: DropKind::Resource,
                id: 12,
                count: amount,
            }],
        )
        .map_err(|_| ())?;
    let amount = amount as u32;
    push.monthly_ticket += amount;
    if let Some(found) = push.rooms.iter_mut().find(|r| r.roomid == request.roomid) {
        found.max_score = found.max_score.max(request.score);
    } else {
        push.rooms.push(Gameroom {
            roomid: request.roomid,
            max_score: request.score,
        });
    }
    Ok((next, amount))
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, request: Cs26126) -> Option<Sc26127> {
    let snapshot = ctx.snapshot?;
    let data = ctx.gamedata?;
    let inv = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    let initial = snapshot.payload(26120)?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let room = data.game_room(request.roomid).ok_or(())?;
        if !unlocked(room, ctx.clock.unix_seconds(), &doc.region).ok_or(())? {
            return Err(());
        }
        let monthly_max = u32::try_from(data.gameset("game_ticket_month").ok_or(())?.key_value)
            .map_err(|_| ())?;
        let total_max =
            u32::try_from(data.gameset("game_room_remax").ok_or(())?.key_value).map_err(|_| ())?;
        let mut push =
            Sc26120::decode(doc.game_room_push.as_deref().unwrap_or(initial)).map_err(|_| ())?;
        let current_month = month(ctx.clock.unix_seconds(), &doc.region);
        if doc.game_room_month.is_some_and(|old| old != current_month) {
            push.monthly_ticket = 0;
        }
        let (ledger, amount) = settle(
            &inv,
            &doc.inventory.clone().unwrap_or_default(),
            &mut push,
            &request,
            room,
            monthly_max,
            total_max,
        )?;
        doc.inventory = Some(ledger);
        doc.game_room_push = Some(push.encode_to_vec());
        doc.game_room_month = Some(current_month);
        Ok::<_, ()>(amount)
    })?;
    Some(match result {
        Ok(amount) => Sc26127 {
            result: 0,
            drop_list: vec![Dropinfo {
                r#type: 1,
                id: 12,
                number: amount,
            }],
        },
        Err(_) => Sc26127 {
            result: 1,
            drop_list: vec![],
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proto::{Resource, Sc11003, Sc15001};

    fn room() -> Value {
        serde_json::json!({"coin_max":5,"add_base":200,"add_type":12,"add_num":{"1":{"1":31,"2":1.3},"2":{"1":6,"2":1},"3":{"1":0,"2":0.9}}})
    }
    fn request(score: u32, times: u32) -> Cs26126 {
        Cs26126 {
            roomid: 1,
            score,
            times,
        }
    }
    fn inventory() -> Inventory {
        let player = Sc11003 {
            resource_list: vec![
                Resource { r#type: 11, num: 5 },
                Resource {
                    r#type: 12,
                    num: 90,
                },
            ],
            ..Default::default()
        };
        Inventory::from_login(&player.encode_to_vec(), &Sc15001::default().encode_to_vec()).unwrap()
    }
    #[test]
    fn settlement_tiers_limits_and_atomic_resources() {
        assert_eq!(reward(&room(), &request(5, 1)), Some(180));
        assert_eq!(reward(&room(), &request(6, 2)), Some(400));
        assert_eq!(reward(&room(), &request(31, 5)), Some(1300));
        assert_eq!(reward(&room(), &request(3101, 1)), Some(260));
        assert_eq!(reward(&room(), &request(0, 6)), None);
        let inv = inventory();
        let original = Ledger::default();
        let mut push = Sc26120 {
            monthly_ticket: 950,
            ..Default::default()
        };
        let (ledger, amount) = settle(
            &inv,
            &original,
            &mut push,
            &request(31, 2),
            &room(),
            1000,
            120,
        )
        .unwrap();
        assert_eq!(amount, 30);
        assert_eq!(push.monthly_ticket, 980);
        assert_eq!(push.rooms[0].max_score, 31);
        assert_eq!(inv.effective(&ledger).balance(DropKind::Resource, 11), 3);
        assert_eq!(inv.effective(&ledger).balance(DropKind::Resource, 12), 120);
        let before = push.clone();
        assert!(settle(&inv, &ledger, &mut push, &request(1, 4), &room(), 1000, 200).is_err());
        assert_eq!(push, before);
    }
    #[test]
    fn settlement_rounds_each_coin_before_multiplying() {
        let mut room = room();
        room["add_base"] = serde_json::json!(101);
        assert_eq!(reward(&room, &request(0, 2)), Some(182));
    }
    #[test]
    fn settlement_unlock_follows_server_timezone() {
        let room =
            serde_json::json!({"unlock_time":{"1":{"1":2024,"2":2,"3":1},"2":{"1":0,"2":0,"3":0}}});
        assert_eq!(unlocked(&room, 1_706_713_200, "JP"), Some(false));
        assert_eq!(unlocked(&room, 1_706_713_201, "JP"), Some(true));
        assert_eq!(unlocked(&room, 1_706_713_201, "EN"), Some(false));
    }
    #[test]
    fn settlement_month_uses_regional_midnight() {
        assert_eq!(month(1_706_713_199, "JP") + 1, month(1_706_713_200, "JP"));
        assert_eq!(month(1_706_713_200, "EN") + 1, month(1_706_745_600, "EN"));
    }
}
