use crate::island::config::IslandConfig;
use crate::network::router::{Commander, Ctx, Reply};
use crate::proto::*;
use prost::Message;

const NORMAL: u32 = 1;
const URGENT: u32 = 2;
const DEFAULT_REWARDS: [[u32; 2]; 4] = [[50, 150], [50, 100], [50, 200], [20, 300]];
const DELIVERY_DELAY_MINUTES: u32 = 1;
const REPLACEMENT_DELAY_MINUTES: u32 = 5;
const URGENT_DURATION: u32 = 86400;
const DEFAULT_DAILY_LIMIT: u32 = 5;
const DEFAULT_DIALOG_ID: u32 = 111001;

const TOMORROW: u32 = 1;
const FUNDS: u32 = 1;
const ISLAND_ITEM_DROP: u32 = 41;
const DAY: u32 = 86_400;

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PeriodState {
    daily_start: u32,
    weekly_start: u32,
}

fn period_starts(now: u32, region: &str) -> (u32, u32) {
    let anchor = i64::from(crate::island::tasks::anchor(region));
    let day = i64::from(DAY);
    let offset = (anchor + day / 2).rem_euclid(day) - day / 2;
    let local_day = (i64::from(now) - offset).div_euclid(day);
    let day_start = local_day * day + offset;
    let week_start = day_start - (local_day + 3).rem_euclid(7) * day;
    (
        u32::try_from(day_start).unwrap_or(0),
        u32::try_from(week_start).unwrap_or(0),
    )
}

fn rollover(snapshot: &mut Sc21201, now: u32, region: &str, state: &mut PeriodState) {
    let (daily_start, weekly_start) = period_starts(now, region);
    if let Some(private) = snapshot.island.private_data.as_mut() {
        if state.daily_start != daily_start {
            private.order_system.daily_slot_num = 0;
        }
        if state.weekly_start != weekly_start {
            private.order_system.time_slot_num = 0;
            private.order_system.favor = 0;
            private.order_system.get_favor.clear();
        }
    }
    state.daily_start = daily_start;
    state.weekly_start = weekly_start;
}

fn daily_limit(snapshot: &Sc21201, config: &IslandConfig) -> u32 {
    let extra = snapshot
        .island
        .public_data
        .ability_list
        .iter()
        .filter_map(|id| config.abilities.get(id))
        .filter(|ability| ability.r#type == 20)
        .map(|ability| ability.effect)
        .fold(0u32, u32::saturating_add);
    config
        .number("order_daily_limit_num")
        .unwrap_or(DEFAULT_DAILY_LIMIT)
        .saturating_add(extra)
}

pub(crate) fn refresh_period(
    snapshot: &mut Sc21201,
    doc: &mut crate::player::document::PlayerDocument,
    now: u32,
) {
    let period = doc.island_order_period.get_or_insert_with(|| {
        let (daily_start, weekly_start) = period_starts(now, &doc.region);
        let day = crate::island::trade::day_end(now, &doc.region);
        let legacy_anchor = crate::island::shop::anchor(&doc.region);
        let adjusted = now.saturating_sub(legacy_anchor) / DAY;
        let legacy_week = adjusted.saturating_sub((adjusted + 3) % 7);
        PeriodState {
            daily_start: if doc.island_restaurant_day == day {
                daily_start
            } else {
                0
            },
            weekly_start: if doc.island_order_week == 0
                || (doc.island_order_week >= DAY && doc.island_order_week / DAY == legacy_week)
            {
                weekly_start
            } else {
                0
            },
        }
    });
    rollover(snapshot, now, &doc.region, period);
}

macro_rules! packet {
    ($name:ident, $req:ty, $resp:ty, $id:expr) => {
        pub struct $name;
        impl crate::packet::Packet for $name {
            const REQUEST: u16 = $id;
            const RESPONSE: u16 = $id + 1;
            type Request = $req;
            type Response = $resp;
        }
    };
}

packet!(Submit, Cs21401, Sc21402, 21401);
packet!(Replace, Cs21403, Sc21404, 21403);
packet!(SubmitUrgent, Cs21405, Sc21406, 21405);

pub(crate) fn transaction<T>(
    ctx: &Ctx<'_>,
    commander: Commander,
    f: impl FnOnce(&mut Sc21201, &IslandConfig, u32) -> Option<T>,
) -> Option<Result<T, crate::player::store::StoreError<()>>> {
    let fallback = IslandConfig::default();
    let config = ctx.gamedata.map_or(&fallback, |data| &data.island);
    ctx.player_state?.write(Some(commander.0), |doc| {
        let mut snapshot = match &doc.island {
            Some(saved) => Sc21201::decode(saved.snapshot.as_slice()).map_err(|_| ())?,
            None => crate::island::snapshot::initial(commander.0, ctx.gamedata),
        };
        let now = ctx.clock.unix_seconds();
        refresh_period(&mut snapshot, doc, now);
        let restaurant_day = super::trade::day_end(now, &doc.region);
        if doc.island_restaurant_day != restaurant_day {
            snapshot.island.public_data.trade_sys.today_num.clear();
            doc.island_restaurant_day = restaurant_day;
        }
        super::order_ops::refresh_firm(&mut snapshot, config, now, &doc.region);
        let result = f(&mut snapshot, config, now).ok_or(())?;
        let saved = crate::island::snapshot::IslandState {
            snapshot: snapshot.encode_to_vec(),
        };
        if !saved.valid(commander.0) {
            return Err(());
        }
        doc.island = Some(saved);
        Ok(result)
    })
}

fn consume(items: &mut [PbIslandItem], costs: &[PbIslandItem]) -> Option<()> {
    let mut totals = std::collections::BTreeMap::<u32, u32>::new();
    for item in costs {
        let total = totals.entry(item.id).or_default();
        *total = total.checked_add(item.num)?;
    }
    for (&id, &num) in &totals {
        if items.iter().find(|item| item.id == id)?.num < num {
            return None;
        }
    }
    for (&id, &num) in &totals {
        let item = items.iter_mut().find(|item| item.id == id)?;
        item.num -= num;
    }
    Some(())
}

fn grant(items: &mut Vec<PbIslandItem>, id: u32, number: u32) {
    if number == 0 {
        return;
    }
    if let Some(item) = items.iter_mut().find(|item| item.id == id) {
        item.num += number;
    } else {
        items.push(PbIslandItem { id, num: number });
    }
}

fn visible(slot: &PbIslandOrderSlot, now: u32) -> bool {
    slot.view_flag != 1 && now >= slot.submit_time
}

fn delay(config: &IslandConfig, replaced: bool) -> u32 {
    let index = usize::from(!replaced);
    let minutes = config
        .setting_value("order_change_time")
        .and_then(|value| value.as_array())
        .and_then(|ranges| ranges.get(index))
        .and_then(|range| range.as_array())
        .and_then(|range| range.first())
        .and_then(|value| value.as_u64())
        .map(|value| value as u32)
        .unwrap_or(if replaced {
            REPLACEMENT_DELAY_MINUTES
        } else {
            DELIVERY_DELAY_MINUTES
        });
    minutes.saturating_mul(60)
}

fn reward(slot: &PbIslandOrderSlot, config: &IslandConfig, urgent: bool) -> (u32, u32) {
    let row = config.order_prices.get(&slot.order_lv);
    let awards = if urgent {
        row.map(|x| x.order_award_special.as_slice())
    } else {
        match slot.cur_select {
            1 => row.map(|x| x.order_easy_award.as_slice()),
            2 => row.map(|x| x.order_award_challenge.as_slice()),
            _ => row.map(|x| x.order_award.as_slice()),
        }
    };
    let fallback = match if urgent { 3 } else { slot.cur_select.min(2) } {
        1 => DEFAULT_REWARDS[1],
        2 => DEFAULT_REWARDS[2],
        3 => DEFAULT_REWARDS[3],
        _ => DEFAULT_REWARDS[0],
    };
    let values = awards
        .filter(|x| x.len() >= 2)
        .map_or(fallback.as_slice(), |x| x);
    (values[0], values[1])
}

fn drops(items: &mut Vec<PbIslandItem>, funds: u32) -> Vec<Dropinfo> {
    grant(items, 1, funds);
    vec![Dropinfo {
        r#type: 41,
        id: 1,
        number: funds,
    }]
}

fn next_slot(
    old: &PbIslandOrderSlot,
    config: &IslandConfig,
    now: u32,
    delay: u32,
    tendency: u32,
) -> PbIslandOrderSlot {
    let mut slot = old.clone();
    slot.r#type = NORMAL;
    slot.cur_select = tendency.min(2);
    slot.start_time = now;
    slot.submit_time = now.saturating_add(delay);
    slot.position = if old.position == 0 {
        old.id
    } else {
        old.position
    };
    slot.dialog_id = if old.dialog_id == 0 {
        DEFAULT_DIALOG_ID
    } else {
        old.dialog_id
    };
    slot.order_lv = old.order_lv.max(1);
    slot.view_flag = 0;
    let target = reward(&slot, config, false)
        .1
        .saturating_mul(config.number("order_award_coefficient").unwrap_or(100))
        / 100;
    if let Some((&id, item)) = config
        .items
        .iter()
        .filter(|(_, item)| item.r#type == 1 && item.order_price > 0 && item.tech_id == 0)
        .min_by_key(|&(&id, _)| (old.cost.iter().any(|cost| cost.id == id), id))
    {
        let count = target
            .saturating_add(item.order_price.saturating_sub(1))
            .checked_div(item.order_price)
            .unwrap_or(1)
            .clamp(1, 999);
        slot.cost = vec![PbIslandItem { id, num: count }];
    } else if slot.cost.is_empty() {
        slot.cost.push(PbIslandItem { id: 1, num: 1 });
    }
    slot
}

fn urgent_slot(
    old: &PbIslandOrderSlot,
    config: &IslandConfig,
    now: u32,
    id: u32,
) -> PbIslandOrderSlot {
    let mut slot = old.clone();
    slot.id = id;
    slot.r#type = URGENT;
    slot.cur_select = 0;
    slot.start_time = now;
    slot.submit_time = now.saturating_add(
        config
            .number("order_special_duration")
            .unwrap_or(URGENT_DURATION),
    );
    slot.position = id;
    slot.dialog_id = DEFAULT_DIALOG_ID;
    slot.view_flag = 0;
    let target = reward(&slot, config, true)
        .1
        .saturating_mul(config.number("order_award_coefficient").unwrap_or(100))
        / 100;
    if let Some((&item_id, item)) = config
        .items
        .iter()
        .find(|(_, item)| item.r#type == 1 && item.order_price > 0 && item.tech_id == 0)
    {
        let count = target
            .saturating_add(item.order_price.saturating_sub(1))
            .checked_div(item.order_price)
            .unwrap_or(1)
            .clamp(1, 999);
        slot.cost = vec![PbIslandItem {
            id: item_id,
            num: count,
        }];
    }
    slot
}

fn maybe_urgent(
    snapshot: &mut Sc21201,
    config: &IslandConfig,
    now: u32,
    random: &mut impl FnMut() -> u32,
) -> Option<PbIslandOrderSlot> {
    let probability = config
        .setting_value("order_special_probability")
        .and_then(|value| value.as_array())
        .and_then(|values| values.first())
        .and_then(|value| value.as_u64())
        .map_or(0, |value| value as u32);
    if random() % 100 >= probability {
        return None;
    }
    let private = snapshot.island.private_data.as_mut()?;
    if private.order_system.time_slot_num >= config.number("order_special_limit_num").unwrap_or(15)
    {
        return None;
    }
    let id = config
        .order_slots
        .iter()
        .find(|(id, row)| {
            row.r#type == URGENT
                && snapshot
                    .island
                    .public_data
                    .ability_list
                    .iter()
                    .any(|ability_id| {
                        config
                            .abilities
                            .get(ability_id)
                            .is_some_and(|ability| ability.r#type == 8 && ability.effect == **id)
                    })
                && !private
                    .order_system
                    .slot_list
                    .iter()
                    .any(|slot| slot.id == **id && slot.r#type == URGENT)
        })
        .map(|(id, _)| *id)?;
    let template = private
        .order_system
        .slot_list
        .iter()
        .find(|slot| slot.r#type == NORMAL)?
        .clone();
    let slot = urgent_slot(&template, config, now, id);
    private.order_system.slot_list.push(slot.clone());
    Some(slot)
}

pub(crate) fn refresh(snapshot: &mut Sc21201, config: &IslandConfig, now: u32) {
    let Some(private) = snapshot.island.private_data.as_mut() else {
        return;
    };
    if private
        .order_system
        .slot_list
        .iter()
        .any(|slot| slot.r#type == NORMAL)
    {
        return;
    }
    let Some((&id, _)) = config
        .order_slots
        .iter()
        .find(|(_, row)| row.r#type == NORMAL)
    else {
        return;
    };
    let template = PbIslandOrderSlot {
        id,
        r#type: NORMAL,
        cur_select: private.order_system.daily_select.min(2),
        start_time: now,
        submit_time: now,
        position: id,
        dialog_id: DEFAULT_DIALOG_ID,
        cost: vec![],
        order_lv: 1,
        view_flag: 0,
    };
    private.order_system.slot_list.push(next_slot(
        &template,
        config,
        now,
        0,
        private.order_system.daily_select,
    ));
}

fn submit_common(
    snapshot: &mut Sc21201,
    config: &IslandConfig,
    now: u32,
    id: u32,
    random: &mut impl FnMut() -> u32,
) -> Option<(PbIslandOrderSlot, Vec<Dropinfo>, Option<PbIslandOrderSlot>)> {
    let limit = daily_limit(snapshot, config);
    let private = snapshot.island.private_data.as_mut()?;
    let index = private
        .order_system
        .slot_list
        .iter()
        .position(|slot| slot.id == id && slot.r#type == NORMAL)?;
    let old = private.order_system.slot_list[index].clone();
    if !visible(&old, now) || private.order_system.daily_slot_num >= limit {
        return None;
    }
    consume(&mut private.item_list, &old.cost)?;
    let (exp, funds) = reward(&old, config, false);
    let item_list = &mut private.item_list;
    let drop_list = drops(item_list, funds);
    snapshot.island.public_data.exp = snapshot.island.public_data.exp.saturating_add(exp);
    private.order_system.daily_slot_num = private.order_system.daily_slot_num.saturating_add(1);
    private.order_system.favor = private
        .order_system
        .favor
        .saturating_add(config.number("order_favor").unwrap_or(20));
    let next = next_slot(
        &old,
        config,
        now,
        delay(config, false),
        private.order_system.daily_select,
    );
    private.order_system.slot_list[index] = next.clone();
    let urgent = maybe_urgent(snapshot, config, now, random);
    Some((next, drop_list, urgent))
}

pub fn submit(ctx: &Ctx<'_>, commander: Commander, req: Cs21401) -> Option<Reply<Sc21402>> {
    let mut random = || {
        let mut bytes = [0; 4];
        let _ = getrandom::fill(&mut bytes);
        u32::from_ne_bytes(bytes)
    };
    let result = transaction(ctx, commander, |s, c, n| {
        submit_common(s, c, n, req.slot_id, &mut random)
    })?;
    Some(match result {
        Ok((slot, drop_list, urgent)) => {
            let reply = Reply::from(Sc21402 {
                result: 0,
                slot,
                drop_list,
            });
            if let Some(urgent) = urgent {
                reply.with_push(
                    21407,
                    &Sc21407 {
                        island_id: commander.0,
                        order_info: urgent,
                    },
                )
            } else {
                reply
            }
        }
        Err(_) => Reply::from(Sc21402 {
            result: 1,
            slot: PbIslandOrderSlot {
                id: req.slot_id,
                ..Default::default()
            },
            drop_list: vec![],
        }),
    })
}

fn replace(
    snapshot: &mut Sc21201,
    config: &IslandConfig,
    now: u32,
    id: u32,
) -> Option<PbIslandOrderSlot> {
    let private = snapshot.island.private_data.as_mut()?;
    let slot = private
        .order_system
        .slot_list
        .iter_mut()
        .find(|slot| slot.id == id && slot.r#type == NORMAL && slot.view_flag != 1)?;
    if !visible(slot, now) {
        return None;
    }
    let next = next_slot(
        slot,
        config,
        now,
        delay(config, true),
        private.order_system.daily_select,
    );
    *slot = next.clone();
    Some(next)
}

pub fn replace_route(ctx: &Ctx<'_>, commander: Commander, req: Cs21403) -> Option<Sc21404> {
    let result = transaction(ctx, commander, |s, c, n| replace(s, c, n, req.slot_id))?;
    Some(match result {
        Ok(slot) => Sc21404 { result: 0, slot },
        Err(_) => Sc21404 {
            result: 1,
            slot: PbIslandOrderSlot {
                id: req.slot_id,
                ..Default::default()
            },
        },
    })
}

fn submit_urgent(
    snapshot: &mut Sc21201,
    config: &IslandConfig,
    now: u32,
    id: u32,
) -> Option<Vec<Dropinfo>> {
    let private = snapshot.island.private_data.as_mut()?;
    let index = private
        .order_system
        .slot_list
        .iter()
        .position(|slot| slot.id == id && slot.r#type == URGENT)?;
    let slot = private.order_system.slot_list[index].clone();
    if slot.view_flag == 1 || now >= slot.submit_time {
        return None;
    }
    consume(&mut private.item_list, &slot.cost)?;
    let (exp, funds) = reward(&slot, config, true);
    let drop_list = drops(&mut private.item_list, funds);
    snapshot.island.public_data.exp = snapshot.island.public_data.exp.saturating_add(exp);
    private.order_system.favor = private
        .order_system
        .favor
        .saturating_add(config.number("order_favor").unwrap_or(20));
    private.order_system.time_slot_num = private.order_system.time_slot_num.saturating_add(1);
    private.order_system.slot_list.remove(index);
    Some(drop_list)
}

pub fn submit_urgent_route(ctx: &Ctx<'_>, commander: Commander, req: Cs21405) -> Option<Sc21406> {
    let result = transaction(ctx, commander, |s, c, n| {
        submit_urgent(s, c, n, req.slot_id)
    })?;
    Some(match result {
        Ok(drop_list) => Sc21406 {
            result: 0,
            drop_list,
        },
        Err(_) => Sc21406 {
            result: 1,
            drop_list: vec![],
        },
    })
}

#[cfg(test)]
mod registered_tests {
    use super::*;
    use crate::player::document::PlayerDocument;

    #[test]
    fn urgent_orders_accumulate_until_monday_and_preserve_rewards() {
        let mut doc = PlayerDocument {
            region: "JP".into(),
            ..Default::default()
        };
        let mut snapshot = super::super::snapshot::initial(1, None);
        let monday = 1_799_593_200;
        let private = snapshot.island.private_data.as_mut().unwrap();
        private.item_list.push(PbIslandItem { id: 2, num: 2 });
        for id in [201, 202] {
            private.order_system.slot_list.push(PbIslandOrderSlot {
                id,
                r#type: URGENT,
                submit_time: monday + DAY,
                cost: vec![PbIslandItem { id: 2, num: 1 }],
                ..Default::default()
            });
        }
        let config = IslandConfig::default();
        for (offset, id) in [(1, 201), (2, 202)] {
            refresh_period(&mut snapshot, &mut doc, monday + offset);
            let drops = submit_urgent(&mut snapshot, &config, monday + offset, id).unwrap();
            assert_eq!((drops[0].id, drops[0].number), (1, 300));
        }
        let private = snapshot.island.private_data.as_mut().unwrap();
        assert_eq!(snapshot.island.public_data.exp, 40);
        assert_eq!(
            private
                .item_list
                .iter()
                .find(|item| item.id == 1)
                .unwrap()
                .num,
            600
        );
        assert_eq!(
            private
                .item_list
                .iter()
                .find(|item| item.id == 2)
                .unwrap()
                .num,
            0
        );
        private.order_system.get_favor.push(1);
        refresh_period(&mut snapshot, &mut doc, monday + 7 * DAY - 1);
        let orders = &snapshot.island.private_data.as_ref().unwrap().order_system;
        assert_eq!((orders.time_slot_num, orders.favor), (2, 40));
        assert_eq!(orders.get_favor, [1]);
        refresh_period(&mut snapshot, &mut doc, monday + 7 * DAY);
        let orders = &snapshot.island.private_data.as_ref().unwrap().order_system;
        assert_eq!((orders.time_slot_num, orders.favor), (0, 0));
        assert!(orders.get_favor.is_empty());
    }

    #[test]
    fn normal_orders_use_the_ability_bonus_and_reset_at_midnight() {
        let mut doc = PlayerDocument {
            region: "JP".into(),
            ..Default::default()
        };
        let mut snapshot = super::super::snapshot::initial(1, None);
        let midnight = 1_799_938_800;
        refresh_period(&mut snapshot, &mut doc, midnight);
        let mut config = IslandConfig::default();
        config.abilities.insert(
            20001,
            super::super::config::Ability {
                r#type: 20,
                effect: 1,
            },
        );
        let orders = &mut snapshot.island.private_data.as_mut().unwrap().order_system;
        orders.daily_slot_num = 5;
        for id in [101, 102] {
            orders.slot_list.push(PbIslandOrderSlot {
                id,
                r#type: NORMAL,
                ..Default::default()
            });
        }
        assert!(submit_common(&mut snapshot, &config, midnight, 101, &mut || 0).is_none());
        snapshot.island.public_data.ability_list.push(20001);
        assert!(submit_common(&mut snapshot, &config, midnight, 101, &mut || 0).is_some());
        assert!(submit_common(&mut snapshot, &config, midnight, 102, &mut || 0).is_none());
        refresh_period(&mut snapshot, &mut doc, midnight + DAY - 1);
        assert!(
            submit_common(&mut snapshot, &config, midnight + DAY - 1, 102, &mut || 0).is_none()
        );
        refresh_period(&mut snapshot, &mut doc, midnight + DAY);
        assert!(submit_common(&mut snapshot, &config, midnight + DAY, 102, &mut || 0).is_some());
    }
}

pub mod alternate_order {
    use super::*;
    fn award(config: &IslandConfig, level: u32, tendency: u32, urgent: bool) -> (u32, u32) {
        let Some(row) = config.order_prices.get(&level) else {
            return (0, 0);
        };
        let values = if urgent {
            &row.order_award_special
        } else if tendency == 1 {
            &row.order_easy_award
        } else if tendency == 3 {
            &row.order_award_challenge
        } else {
            &row.order_award
        };
        values
            .first()
            .copied()
            .zip(values.get(1).copied())
            .unwrap_or((0, 0))
    }

    fn pay(items: &mut Vec<PbIslandItem>, costs: &[PbIslandItem]) -> bool {
        let mut totals = std::collections::BTreeMap::<u32, u32>::new();
        for cost in costs {
            let Some(total) = totals
                .get(&cost.id)
                .copied()
                .unwrap_or(0)
                .checked_add(cost.num)
            else {
                return false;
            };
            totals.insert(cost.id, total);
        }
        if totals.iter().any(|(id, num)| {
            items
                .iter()
                .find(|item| item.id == *id)
                .is_none_or(|item| item.num < *num)
        }) {
            return false;
        }
        for (id, num) in totals {
            if let Some(item) = items.iter_mut().find(|item| item.id == id) {
                item.num -= num;
            }
        }
        items.retain(|item| item.num > 0);
        true
    }

    fn add(items: &mut Vec<PbIslandItem>, id: u32, num: u32) -> bool {
        if let Some(item) = items.iter_mut().find(|item| item.id == id) {
            let Some(total) = item.num.checked_add(num) else {
                return false;
            };
            item.num = total;
        } else {
            items.push(PbIslandItem { id, num });
        }
        true
    }

    fn visible(slot: &PbIslandOrderSlot, now: u32) -> bool {
        slot.view_flag != TOMORROW
            && match slot.r#type {
                NORMAL => now >= slot.submit_time,
                URGENT => now < slot.submit_time,
                _ => false,
            }
    }

    fn replacement_cost(
        config: &IslandConfig,
        snapshot: &Sc21201,
        slot: &PbIslandOrderSlot,
        funds: u32,
    ) -> Vec<PbIslandItem> {
        let Some(private) = snapshot.island.private_data.as_ref() else {
            return slot.cost.clone();
        };
        let finished = &snapshot.island.public_data.tech.finish_list;
        let mut candidates = config
            .items
            .iter()
            .filter(|(id, item)| {
                item.r#type == 1
                    && item.order_price > 0
                    && (item.tech_id == 0 || finished.contains(&item.tech_id))
                    && (**id < 3000
                        || private
                            .item_list
                            .iter()
                            .any(|owned| owned.id == **id && owned.num > 0))
            })
            .collect::<Vec<_>>();
        candidates.sort_by_key(|(id, _)| **id);
        if candidates.is_empty() {
            return slot.cost.clone();
        }
        let coefficient = config.number("order_award_coefficient").unwrap_or(100);
        let target = funds.saturating_mul(coefficient) / 100;
        let order_id = slot.id as usize % candidates.len();
        let (id, item) = candidates[order_id];
        let count = target.saturating_add(item.order_price / 2) / item.order_price;
        vec![PbIslandItem {
            id: *id,
            num: count.clamp(1, 999),
        }]
    }

    fn replace_order(
        snapshot: &mut Sc21201,
        config: &IslandConfig,
        now: u32,
        slot_id: u32,
    ) -> (u32, PbIslandOrderSlot) {
        let Some(private) = snapshot.island.private_data.as_ref() else {
            return (1, PbIslandOrderSlot::default());
        };
        let Some(index) = private
            .order_system
            .slot_list
            .iter()
            .position(|slot| slot.id == slot_id && slot.r#type == NORMAL && visible(slot, now))
        else {
            return (1, PbIslandOrderSlot::default());
        };
        let mut slot = private.order_system.slot_list[index].clone();
        let (_, funds) = award(config, slot.order_lv, slot.cur_select, false);
        slot.cost = replacement_cost(config, snapshot, &slot, funds);
        slot.start_time = now;
        slot.submit_time = now.saturating_add(delay(config, true));
        slot.view_flag = 0;
        let Some(private) = snapshot.island.private_data.as_mut() else {
            return (1, PbIslandOrderSlot::default());
        };
        private.order_system.slot_list[index] = slot.clone();
        (0, slot)
    }

    fn settle(
        snapshot: &mut Sc21201,
        config: &IslandConfig,
        now: u32,
        region: &str,
        slot_id: u32,
        urgent: bool,
    ) -> (
        u32,
        PbIslandOrderSlot,
        Vec<Dropinfo>,
        Vec<PbIslandOrderSlot>,
    ) {
        let empty = PbIslandOrderSlot::default();
        let Some(private) = snapshot.island.private_data.as_ref() else {
            return (1, empty, Vec::new(), Vec::new());
        };
        let order_limit = daily_limit(snapshot, config);
        let Some(index) = private.order_system.slot_list.iter().position(|slot| {
            slot.id == slot_id
                && slot.r#type == if urgent { URGENT } else { NORMAL }
                && visible(slot, now)
        }) else {
            return (1, empty, Vec::new(), Vec::new());
        };
        if !urgent && private.order_system.daily_slot_num >= order_limit {
            return (1, empty, Vec::new(), Vec::new());
        }
        let slot = private.order_system.slot_list[index].clone();
        let (exp, funds) = award(config, slot.order_lv, slot.cur_select, urgent);
        if exp == 0 && funds == 0 {
            return (1, empty, Vec::new(), Vec::new());
        }
        let Some(exp_total) = snapshot.island.public_data.exp.checked_add(exp) else {
            return (1, empty, Vec::new(), Vec::new());
        };
        let favor = config.number("order_favor").unwrap_or(20);
        let Some(favor_total) = private.order_system.favor.checked_add(favor) else {
            return (1, empty, Vec::new(), Vec::new());
        };
        let mut updated_items = private.item_list.clone();
        if !pay(&mut updated_items, &slot.cost)
            || (funds > 0 && !add(&mut updated_items, FUNDS, funds))
        {
            return (1, empty, Vec::new(), Vec::new());
        }

        let next_cost = (!urgent).then(|| replacement_cost(config, snapshot, &slot, funds));
        snapshot.island.public_data.exp = exp_total;
        let private = snapshot
            .island
            .private_data
            .as_mut()
            .expect("private data was checked");
        private.item_list = updated_items;
        private.order_system.favor = favor_total;
        let mut drops = Vec::new();
        if funds > 0 {
            drops.push(Dropinfo {
                r#type: ISLAND_ITEM_DROP,
                id: FUNDS,
                number: funds,
            });
        }
        let mut returned_slot = empty;
        let mut updates = Vec::new();
        if urgent {
            private.order_system.time_slot_num =
                private.order_system.time_slot_num.saturating_add(1);
            private.order_system.slot_list.remove(index);
        } else {
            private.order_system.daily_slot_num =
                private.order_system.daily_slot_num.saturating_add(1);
            let limit = order_limit;
            let mut next = slot.clone();
            next.start_time = now;
            next.submit_time = now.saturating_add(delay(config, false));
            next.view_flag = 0;
            if private.order_system.daily_slot_num >= limit {
                next.submit_time = next_day(now, region);
                next.view_flag = TOMORROW;
                for (other_index, other) in private.order_system.slot_list.iter_mut().enumerate() {
                    if other_index != index && other.r#type == NORMAL && other.view_flag != TOMORROW
                    {
                        other.submit_time = next.submit_time;
                        other.view_flag = TOMORROW;
                        updates.push(other.clone());
                    }
                }
            }
            next.cost = next_cost.unwrap_or_default();
            private.order_system.slot_list[index] = next.clone();
            returned_slot = next;
        }
        (0, returned_slot, drops, updates)
    }

    fn next_day(now: u32, region: &str) -> u32 {
        let anchor = crate::island::tasks::anchor(region);
        (now.saturating_sub(anchor) / DAY).saturating_add(1) * DAY + anchor
    }

    fn delay(config: &IslandConfig, replacing: bool) -> u32 {
        let side = usize::from(!replacing);
        config
            .setting_value("order_change_time")
            .and_then(serde_json::Value::as_array)
            .and_then(|values| values.get(side))
            .and_then(serde_json::Value::as_array)
            .and_then(|range| {
                let min = range.first()?.as_u64()? as u32;
                let max = range.get(1)?.as_u64()? as u32;
                Some(min + (max.saturating_sub(min) / 2))
            })
            .unwrap_or(60)
            .saturating_mul(60)
    }

    fn transact<T>(
        ctx: &Ctx<'_>,
        commander: Commander,
        f: impl FnOnce(&mut Sc21201, &IslandConfig, u32, &str) -> Option<T>,
    ) -> Option<Result<T, crate::player::store::StoreError<()>>> {
        let fallback = IslandConfig::default();
        let config = ctx.gamedata.map_or(&fallback, |data| &data.island);
        ctx.player_state?.write(Some(commander.0), |doc| {
            let mut snapshot = match &doc.island {
                Some(saved) => Sc21201::decode(saved.snapshot.as_slice()).map_err(|_| ())?,
                None => crate::island::snapshot::initial(commander.0, ctx.gamedata),
            };
            let region = doc.region.clone();
            let now = ctx.clock.unix_seconds();
            refresh_period(&mut snapshot, doc, now);
            let value = f(&mut snapshot, config, now, &region).ok_or(())?;
            let saved = crate::island::snapshot::IslandState {
                snapshot: snapshot.encode_to_vec(),
            };
            if !saved.valid(commander.0) {
                return Err(());
            }
            doc.island = Some(saved);
            Ok(value)
        })
    }

    pub fn replace(ctx: &Ctx<'_>, commander: Commander, req: Cs21403) -> Option<Sc21404> {
        let result = transact(ctx, commander, |snapshot, config, now, _region| {
            Some(replace_order(snapshot, config, now, req.slot_id))
        })?;
        let (result_code, slot) = result.ok()?;
        Some(Sc21404 {
            result: result_code,
            slot,
        })
    }

    pub fn submit(ctx: &Ctx<'_>, commander: Commander, req: Cs21401) -> Option<Reply<Sc21402>> {
        let result = transact(ctx, commander, |snapshot, config, now, region| {
            Some(settle(snapshot, config, now, region, req.slot_id, false))
        })?;
        let (result_code, slot, drop_list, updates) = result.ok()?;
        let response = Sc21402 {
            result: result_code,
            slot,
            drop_list,
        };
        let mut reply = Reply::from(response);
        for order_info in updates {
            reply = reply.with_push(
                21407,
                &Sc21407 {
                    island_id: commander.0,
                    order_info,
                },
            );
        }
        Some(reply)
    }

    pub fn submit_urgent(ctx: &Ctx<'_>, commander: Commander, req: Cs21405) -> Option<Sc21406> {
        let result = transact(ctx, commander, |snapshot, config, now, region| {
            Some(settle(snapshot, config, now, region, req.slot_id, true))
        })?;
        let (result_code, _, drop_list, _) = result.ok()?;
        Some(Sc21406 {
            result: result_code,
            drop_list,
        })
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        fn sample_config() -> IslandConfig {
            let mut config = IslandConfig::default();
            config.order_prices.insert(
                1,
                crate::island::config::OrderPrice {
                    order_easy_award: vec![10, 20],
                    order_award: vec![15, 30],
                    order_award_challenge: vec![20, 40],
                    order_award_special: vec![5, 50],
                },
            );
            config
        }

        #[test]
        fn order_awards_follow_level_difficulty_and_urgent_table() {
            let config = sample_config();
            assert_eq!(award(&config, 1, 1, false), (10, 20));
            assert_eq!(award(&config, 1, 3, false), (20, 40));
            assert_eq!(award(&config, 1, 0, true), (5, 50));
        }

        #[test]
        fn order_submission_consumes_cost_once_and_replaces_slot() {
            let config = sample_config();
            let mut snapshot = crate::island::snapshot::initial(1, None);
            let private = snapshot.island.private_data.as_mut().unwrap();
            private.item_list.push(PbIslandItem { id: 50, num: 2 });
            private.order_system.slot_list.push(PbIslandOrderSlot {
                id: 7,
                r#type: NORMAL,
                cur_select: 0,
                start_time: 1,
                submit_time: 10,
                position: 1,
                dialog_id: 1,
                cost: vec![PbIslandItem { id: 50, num: 1 }],
                order_lv: 1,
                view_flag: 0,
            });
            assert_eq!(settle(&mut snapshot, &config, 10, "JP", 7, false).0, 0);
            let private = snapshot.island.private_data.as_ref().unwrap();
            assert_eq!(
                private
                    .item_list
                    .iter()
                    .find(|item| item.id == 50)
                    .unwrap()
                    .num,
                1
            );
            assert_eq!(
                private
                    .item_list
                    .iter()
                    .find(|item| item.id == FUNDS)
                    .unwrap()
                    .num,
                30
            );
            assert_eq!(private.order_system.daily_slot_num, 1);
            assert_eq!(settle(&mut snapshot, &config, 10, "JP", 7, false).0, 1);
        }

        #[test]
        fn urgent_order_submission_pays_and_removes_slot() {
            let config = sample_config();
            let mut snapshot = crate::island::snapshot::initial(1, None);
            let private = snapshot.island.private_data.as_mut().unwrap();
            private.item_list.push(PbIslandItem { id: 50, num: 2 });
            private.order_system.slot_list.push(PbIslandOrderSlot {
                id: 8,
                r#type: URGENT,
                cost: vec![PbIslandItem { id: 50, num: 2 }],
                order_lv: 1,
                submit_time: 100,
                ..Default::default()
            });
            let (result, _, drops, _) = settle(&mut snapshot, &config, 10, "JP", 8, true);
            assert_eq!(result, 0);
            assert_eq!(drops[0].number, 50);
            let private = snapshot.island.private_data.as_ref().unwrap();
            assert!(!private.item_list.iter().any(|item| item.id == 50));
            assert!(
                !private
                    .order_system
                    .slot_list
                    .iter()
                    .any(|slot| slot.id == 8)
            );
            assert_eq!(private.order_system.time_slot_num, 1);
            assert_eq!(snapshot.island.public_data.exp, 5);
        }

        #[test]
        fn replacing_order_schedules_a_new_order() {
            let config = sample_config();
            let mut snapshot = crate::island::snapshot::initial(1, None);
            let private = snapshot.island.private_data.as_mut().unwrap();
            private.order_system.slot_list.push(PbIslandOrderSlot {
                id: 7,
                r#type: NORMAL,
                order_lv: 1,
                submit_time: 10,
                cost: vec![PbIslandItem { id: 50, num: 1 }],
                ..Default::default()
            });
            let (result, slot) = replace_order(&mut snapshot, &config, 10, 7);
            assert_eq!(result, 0);
            assert_eq!(slot.id, 7);
            assert!(slot.submit_time > 10);
            assert_eq!(
                snapshot
                    .island
                    .private_data
                    .as_ref()
                    .unwrap()
                    .order_system
                    .slot_list[0],
                slot
            );
        }

        #[test]
        fn order_daily_and_weekly_counters_roll_over_at_server_boundaries() {
            let now = 1_800_000_000;
            let (daily_start, weekly_start) = period_starts(now, "JP");
            let mut snapshot = crate::island::snapshot::initial(1, None);
            let private = snapshot.island.private_data.as_mut().unwrap();
            private.order_system.daily_slot_num = 4;
            private.order_system.time_slot_num = 9;
            let mut state = PeriodState {
                daily_start,
                weekly_start,
            };

            rollover(&mut snapshot, now + 1, "JP", &mut state);
            assert_eq!(
                snapshot
                    .island
                    .private_data
                    .as_ref()
                    .unwrap()
                    .order_system
                    .daily_slot_num,
                4
            );
            rollover(&mut snapshot, daily_start + DAY + 1, "JP", &mut state);
            let orders = &snapshot.island.private_data.as_ref().unwrap().order_system;
            assert_eq!(orders.daily_slot_num, 0);
            assert_eq!(orders.time_slot_num, 9);
            rollover(&mut snapshot, weekly_start + 7 * DAY + 1, "JP", &mut state);
            let orders = &snapshot.island.private_data.as_ref().unwrap().order_system;
            assert_eq!(orders.daily_slot_num, 0);
            assert_eq!(orders.time_slot_num, 0);
        }
    }
}
