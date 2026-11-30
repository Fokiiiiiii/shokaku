use crate::{
    gm::command as gm,
    inventory::ledger::{Cost, Drop, DropKind, Inventory, Ledger},
    network::router::{Commander, Ctx, Reply},
    player::document::PlayerDocument,
    player::gamedata::{self, GameData},
    proto::{
        Activityinfo, Cs11202, Dropinfo, Sc11101, Sc11200, Sc11201, Sc11203, Sc12042, Sc13001,
        Shipinfo,
    },
};
use prost::Message;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

const STAGES: u32 = 51601;
const POINTS: u32 = 51607;
const SHOP: u32 = 51608;
const BUILD: u32 = 51612;
const BUILD_POOL: u32 = 4;
const POINT_ITEM: u32 = 66111;
const FIRST_MAP: u32 = 2070001;
const ACTIVITIES: [u32; 7] = [STAGES, 51602, 51603, POINTS, SHOP, 51611, BUILD];
const PAST_MAP: u32 = 51141;
const PAST_MAP_POINTS: u32 = 51144;
const PAST_MAP_SHOP: u32 = 51136;
const PAST_POINTS: u32 = 51021;
const PAST_MAP_ACTIVITIES: &[u32] = &[
    PAST_MAP,
    51142,
    51126,
    51137,
    51143,
    PAST_MAP_POINTS,
    PAST_MAP_SHOP,
];
const PAST_POINTS_ACTIVITIES: &[u32] = &[PAST_POINTS, 51022];
const EVENT_IDS: [u32; 3] = [STAGES, PAST_MAP, PAST_POINTS];

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct EventState {
    starts: u32,
    ends: u32,
    points: u32,
    spent: u32,
    claimed: BTreeSet<u32>,
    purchases: BTreeMap<u32, u32>,
    pub(crate) builds: u32,
    past: BTreeMap<u32, EventState>,
}

impl EventState {
    pub(crate) fn valid(&self) -> bool {
        self.spent <= self.points
            && self.claimed.len() <= 100
            && self.purchases.len() <= 100
            && self.past.iter().all(|(&id, event)| {
                matches!(id, PAST_MAP | PAST_POINTS) && event.past.is_empty() && event.valid()
            })
    }

    pub(crate) fn open(&self, now: u32) -> bool {
        self.starts <= now && now < self.ends
    }

    fn event(&self, id: u32) -> Option<&EventState> {
        if id == STAGES {
            Some(self)
        } else {
            self.past.get(&id)
        }
    }

    fn event_mut(&mut self, id: u32) -> Option<&mut EventState> {
        if id == STAGES {
            Some(self)
        } else {
            self.past.get_mut(&id)
        }
    }

    fn info(&self, id: u32) -> Activityinfo {
        let mut info = Activityinfo {
            id,
            stop_time: self.ends,
            ..Default::default()
        };
        match id {
            POINTS | PAST_MAP_POINTS | PAST_POINTS => {
                info.data1 = Some(self.points);
                info.data2 = Some(self.starts);
                info.data4 = Some(self.points - self.spent);
                info.data1_list = self.claimed.iter().copied().collect();
            }
            SHOP | PAST_MAP_SHOP => {
                (info.data1_list, info.data2_list) = self
                    .purchases
                    .iter()
                    .map(|(&id, &count)| (id, count))
                    .unzip();
            }
            BUILD => info.data1 = Some(self.builds),
            _ => {}
        }
        info
    }
}

fn activities(id: u32) -> &'static [u32] {
    match id {
        STAGES => &ACTIVITIES,
        PAST_MAP => PAST_MAP_ACTIVITIES,
        PAST_POINTS => PAST_POINTS_ACTIVITIES,
        _ => &[],
    }
}

fn event_for_activity(id: u32) -> Option<u32> {
    EVENT_IDS
        .into_iter()
        .find(|&event| activities(event).contains(&id))
}

pub(crate) fn can_toggle(data: &GameData, id: u32) -> bool {
    event_for_activity(id).is_some_and(|event| {
        event_name(data, event).is_some()
            && activities(event)
                .iter()
                .all(|&id| data.activity_template(id).is_some())
    })
}

pub(crate) fn event_name(data: &GameData, id: u32) -> Option<&str> {
    let map = match event_for_activity(id)? {
        STAGES => FIRST_MAP,
        PAST_MAP => 2060001,
        _ => return Some("信濃ちゃん"),
    };
    let title = data
        .world_config("expedition_data_by_map", map)?
        .get("name")?
        .as_str()?;
    title.split(['・', '·', '|']).next()
}

pub(crate) fn command(
    ctx: &Ctx<'_>,
    commander: Commander,
    verb: &str,
    args: &str,
) -> Reply<Sc11101> {
    let Some(data) = ctx.gamedata else {
        return gm::response(1, gm::unavailable(ctx));
    };
    let (key, days) = match (verb, args.rsplit_once(' ')) {
        ("on", Some((key, days))) if days.bytes().all(|byte| byte.is_ascii_digit()) => (
            key,
            days.parse::<u32>()
                .ok()
                .filter(|days| *days > 0 && *days <= 365),
        ),
        _ => (args, Some(7)),
    };
    let id = key.parse::<u32>().ok();
    if verb == "list" {
        let query = key.to_lowercase();
        let mut lines = Vec::new();
        for event in EVENT_IDS {
            let name = event_name(data, event).unwrap_or_default();
            if name.to_lowercase().contains(&query)
                || activities(event)
                    .iter()
                    .any(|id| id.to_string().contains(key))
            {
                let status = if can_toggle(data, event) {
                    "開催可"
                } else {
                    "未対応"
                };
                lines.push(format!("{event} {name} [{status}]"));
            }
        }
        if !key.is_empty() {
            lines.extend(
                data.world_configs("activity_template")
                    .filter_map(|(id, row)| {
                        let title = row
                            .get("title_res_tag")
                            .and_then(Value::as_str)
                            .unwrap_or_default();
                        if event_for_activity(id).is_none()
                            && (id.to_string().contains(key)
                                || title.to_lowercase().contains(&query))
                        {
                            Some(format!("{id} {title} [未対応]"))
                        } else {
                            None
                        }
                    })
                    .take(8),
            );
        } else {
            lines.push("その他のイベントは未対応です。IDで検索できます。".into());
        }
        return if lines.is_empty() {
            gm::name_matches(ctx, &[], 0)
        } else {
            gm::response(0, lines.join("\n"))
        };
    }
    let selected = id.and_then(event_for_activity).or_else(|| {
        EVENT_IDS
            .into_iter()
            .find(|&id| event_name(data, id).is_some_and(|name| name.eq_ignore_ascii_case(key)))
    });
    let Some((selected, name, days)) = selected
        .filter(|&id| can_toggle(data, id) && matches!(verb, "on" | "off"))
        .and_then(|id| Some((id, event_name(data, id)?, days?)))
    else {
        return gm::response(1, gm::invalid(ctx));
    };
    gm::change(ctx, commander, |doc| {
        let now = ctx.clock.unix_seconds();
        let all = doc.gm_event.get_or_insert_with(EventState::default);
        let event = if selected == STAGES {
            all
        } else {
            all.past.entry(selected).or_default()
        };
        let label = if verb == "on" {
            if !event.open(now) {
                *event = EventState {
                    starts: now,
                    past: std::mem::take(&mut event.past),
                    ..Default::default()
                };
            }
            event.ends = now.saturating_add(days * 86_400);
            gm::localized(
                ctx,
                ["開催しました", "Opened", "已开启", "已開啟", "개최했습니다"],
            )
        } else {
            event.ends = now;
            gm::localized(
                ctx,
                ["終了しました", "Closed", "已结束", "已結束", "종료했습니다"],
            )
        };
        let mut reply = gm::response(0, format!("{label} {selected} {name}"));
        if selected == STAGES
            && let Some(baseline) = ctx
                .snapshot
                .and_then(|snapshot| snapshot.payload(11200))
                .and_then(|payload| Sc11200::decode(payload).ok())
        {
            for mut info in baseline.activity_list {
                if conflicting_build(data, info.id) {
                    if event.open(now) {
                        info.stop_time = now;
                    }
                    reply = reply.with_push(
                        11201,
                        &Sc11201 {
                            activity_info: info,
                        },
                    );
                }
            }
        }
        for &id in activities(selected) {
            reply = reply.with_push(
                11201,
                &Sc11201 {
                    activity_info: event.info(id),
                },
            );
        }
        Ok(reply)
    })
}

fn conflicting_build(data: &GameData, id: u32) -> bool {
    id != BUILD
        && data.activity_template(id).is_some_and(|row| {
            number(row, "type") == Some(1) && number(row, "config_id") == Some(BUILD_POOL)
        })
}

pub(crate) fn project(
    payload: &[u8],
    state: &EventState,
    now: u32,
    data: Option<&GameData>,
) -> Option<Vec<u8>> {
    let mut message = Sc11200::decode(payload).ok()?;
    let open = state.open(now);
    message.activity_list.retain(|info| {
        !event_for_activity(info.id)
            .is_some_and(|id| state.event(id).is_some_and(|event| event.ends != 0))
            && !(open && data.is_some_and(|data| conflicting_build(data, info.id)))
    });
    for id in EVENT_IDS {
        if let Some(event) = state.event(id).filter(|event| event.open(now)) {
            message
                .activity_list
                .extend(activities(id).iter().map(|&id| event.info(id)));
        }
    }
    Some(message.encode_to_vec())
}

pub(crate) fn chapter_is_open(doc: &PlayerDocument, chapter: u32, now: u32) -> bool {
    chapter_event(chapter).is_none_or(|id| {
        doc.gm_event
            .as_ref()
            .and_then(|state| state.event(id))
            .map_or(id != STAGES, |event| event.open(now))
    })
}

fn chapter_event(chapter: u32) -> Option<u32> {
    match chapter {
        2070001..=2070006 | 2070041 | 2070051 | 2070052 => Some(STAGES),
        2060001..=2060006 | 2060021..=2060026 | 2060041 | 2060051 | 2060052 => Some(PAST_MAP),
        _ => None,
    }
}

pub(crate) fn award_points(
    doc: &mut PlayerDocument,
    now: u32,
    chapter: u32,
) -> Option<(Option<Dropinfo>, Activityinfo)> {
    let (event_id, activity, drop) = match chapter {
        2070001..=2070006 => (
            STAGES,
            POINTS,
            Some((8, POINT_ITEM, 30 * (chapter - 2070000))),
        ),
        2070041 => (STAGES, POINTS, Some((8, POINT_ITEM, 800))),
        2060001..=2060006 => (
            PAST_MAP,
            PAST_MAP_POINTS,
            Some((1, 751, 30 * (chapter - 2060000))),
        ),
        2060021..=2060026 => (
            PAST_MAP,
            PAST_MAP_POINTS,
            Some((1, 751, 90 + 15 * (chapter - 2060020))),
        ),
        2060041 => (PAST_MAP, PAST_MAP_POINTS, Some((1, 751, 800))),
        101..=999 => (PAST_POINTS, PAST_POINTS, None),
        _ => return None,
    };
    let event = doc
        .gm_event
        .as_mut()
        .and_then(|state| state.event_mut(event_id))
        .filter(|event| event.open(now))?;
    event.points = event
        .points
        .saturating_add(drop.map_or(20, |(_, _, count)| count));
    Some((
        drop.map(|(kind, id, number)| Dropinfo {
            r#type: kind,
            id,
            number,
        }),
        event.info(activity),
    ))
}

fn number(row: &Value, field: &str) -> Option<u32> {
    u32::try_from(row.get(field)?.as_u64()?).ok()
}

fn configured_rewards(
    data: &GameData,
    event: &mut EventState,
    request: &Cs11202,
    now: u32,
) -> Option<Vec<Dropinfo>> {
    let threshold = request.arg1?;
    let config = data.world_config("activity_event_pt", request.activity_id)?;
    let targets = config.get("target")?.as_array()?;
    let drops = config.get("drop_client")?.as_array()?;
    let day = now.saturating_sub(event.starts) / 86_400 + 1;
    if !matches!(request.cmd, 1 | 4)
        || threshold > event.points
        || !targets
            .iter()
            .any(|target| target.as_u64() == Some(u64::from(threshold)))
    {
        return None;
    }
    let mut rewards = Vec::new();
    for (index, (target, drop)) in targets.iter().zip(drops).enumerate() {
        let target = u32::try_from(target.as_u64()?).ok()?;
        let unlock_day = config
            .get("day_unlock")
            .and_then(|days| gamedata::list_entry(days, index))
            .and_then(Value::as_u64)
            .unwrap_or(0);
        if target > threshold
            || request.cmd == 1 && target != threshold
            || event.claimed.contains(&target)
            || unlock_day > u64::from(day)
        {
            continue;
        }
        let mut kind = gamedata::list_entry(drop, 0)?.as_u64()? as u32;
        let mut id = gamedata::list_entry(drop, 1)?.as_u64()? as u32;
        let count = gamedata::list_entry(drop, 2)?.as_u64()? as u32;
        if kind == 8 {
            let choices = data
                .world_config("item_virtual_data_statistics", id)?
                .get("display_icon")?
                .as_array()?;
            if let Some(choice) = choices.get(target as usize % choices.len().max(1)) {
                kind = choice.get(0)?.as_u64()? as u32;
                id = choice.get(1)?.as_u64()? as u32;
            } else if id == 54051 {
                kind = 2;
                id = [18003, 18013, 18023, 18033][target as usize % 4];
            }
        }
        rewards.push(Dropinfo {
            r#type: kind,
            id,
            number: count,
        });
        event.claimed.insert(target);
    }
    (!rewards.is_empty()).then_some(rewards)
}

fn purchase(
    data: &GameData,
    event: &mut EventState,
    request: &Cs11202,
    inventory: &Inventory,
    ledger: &mut Ledger,
) -> Option<Vec<Dropinfo>> {
    let id = request.arg1?;
    let count = request.arg2.filter(|count| *count > 0)?;
    let goods = data.world_config("activity_shop_template", id)?;
    if request.cmd != 1 || number(goods, "activity")? != request.activity_id {
        return None;
    }
    let currency = number(goods, "resource_type")?;
    let category = number(goods, "resource_category")?;
    let mut cost = number(goods, "resource_num")?.checked_mul(count)?;
    let bought = event.purchases.entry(id).or_default();
    let limit = number(goods, "num_limit")?;
    let total = bought.checked_add(count)?;
    if limit != 0 && total > limit {
        return None;
    }
    match (request.activity_id, category, currency) {
        (SHOP, 8, POINT_ITEM) => {
            if cost > event.points - event.spent {
                return None;
            }
            event.spent += cost;
            cost = 0;
        }
        (PAST_MAP_SHOP, 1, 751) => {
            let legacy_cost = cost.min(event.points - event.spent);
            event.spent += legacy_cost;
            cost -= legacy_cost;
        }
        (_, 1 | 2, _) => {}
        _ => return None,
    }
    if cost != 0 {
        *ledger = inventory
            .spend(
                ledger,
                &[Cost {
                    kind: DropKind::from_lua(category),
                    id: currency,
                    count: u64::from(cost),
                }],
            )
            .ok()?;
    }
    *bought = total;
    Some(vec![Dropinfo {
        r#type: number(goods, "commodity_type")?,
        id: number(goods, "commodity_id")?,
        number: number(goods, "num")?.checked_mul(count)?,
    }])
}

pub(crate) fn project_shop_currency(
    payload: &[u8],
    state: &EventState,
    now: u32,
) -> Option<Vec<u8>> {
    let Some(event) = state.event(PAST_MAP).filter(|event| event.open(now)) else {
        return Some(payload.to_vec());
    };
    use crate::wire::{WireField, WireMessage, WireValue};
    let mut wire = WireMessage::parse(payload)?;
    let mut resource = WireMessage::default();
    resource.set_varint(1, 751);
    resource.set_varint(2, u64::from(event.points - event.spent));
    for field in &mut wire.fields {
        if let (5, WireValue::LengthDelimited(bytes)) = (field.tag, &mut field.value) {
            let mut row = WireMessage::parse(bytes)?;
            if row.last_varint(1) == Some(751) {
                let count = row
                    .last_varint(2)?
                    .saturating_add(u64::from(event.points - event.spent));
                row.set_varint(2, count.min(u64::from(u32::MAX)));
                *bytes = row.encode();
                return Some(wire.encode());
            }
        }
    }
    wire.fields.push(WireField {
        tag: 5,
        value: WireValue::LengthDelimited(resource.encode()),
    });
    Some(wire.encode())
}

fn reward_ship(ctx: &Ctx<'_>, doc: &mut PlayerDocument, template_id: u32) -> Option<Shipinfo> {
    let data = ctx.gamedata?;
    let template = data.ship_template(template_id)?;
    let roster = crate::login::roster::Roster::new(ctx.snapshot?, ctx.grant, doc);
    let id = roster
        .owned_ids()
        .last()
        .copied()
        .unwrap_or(0)
        .checked_add(1)?
        .max(template.group_type);
    let mut config = crate::ship::grant::GrantConfig::default();
    config.ships.mode = crate::ship::grant::ShipMode::Groups;
    config.ships.groups = vec![template.group_type];
    config.level = crate::ship::grant::Maximum::Value(1);
    config.intimacy = crate::ship::grant::Maximum::Value(0);
    config.oath = false;
    config.retrofit = crate::ship::grant::Retrofit::None;
    config.strength = crate::ship::grant::Retrofit::None;
    config.id_offset = id - template.group_type;
    config.create_time = ctx.clock.unix_seconds();
    let ship = crate::ship::grant::build_one(data, &config, template_id)
        .ok()?
        .ships
        .into_iter()
        .next()?;
    doc.gm
        .get_or_insert_with(Default::default)
        .ships
        .insert(ship.id, ship.encode_to_vec());
    Some(ship)
}

pub(crate) fn operation(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: &Cs11202,
) -> Option<Reply<Sc11203>> {
    if !matches!(
        request.activity_id,
        POINTS | SHOP | BUILD | PAST_MAP_POINTS | PAST_MAP_SHOP | PAST_POINTS
    ) {
        return None;
    }
    let fail = Sc11203 {
        result: 1,
        ..Default::default()
    };
    let now = ctx.clock.unix_seconds();
    let state = ctx.player_state?;
    let data = ctx.gamedata?;
    let event_id = event_for_activity(request.activity_id)?;
    let open = state.read(Some(commander.0), |doc| {
        doc.gm_event
            .as_ref()?
            .event(event_id)
            .map(|event| event.open(now))
    })?;
    if open.is_none() && event_id != STAGES {
        return None;
    }
    if open != Some(true) {
        return Some(fail.into());
    }
    if request.activity_id == BUILD {
        if request.cmd != 1 || request.arg2 == Some(1) {
            return Some(fail.into());
        }
        let build = crate::ship::build_retire::build_activity(
            ctx,
            commander,
            crate::proto::Cs12002 {
                id: BUILD_POOL,
                count: request.arg1.unwrap_or_default(),
                costtype: 0,
            },
        )?;
        return Some(
            Sc11203 {
                result: build.result,
                build: build.build_info,
                ..Default::default()
            }
            .into(),
        );
    }
    let snapshot = ctx.snapshot?;
    let inventory = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    let stored = state.write(Some(commander.0), |doc| {
        let mut event = doc
            .gm_event
            .as_ref()
            .and_then(|state| state.event(event_id))
            .cloned()
            .filter(|event| event.open(now))
            .ok_or(())?;
        let mut ledger = doc.inventory.clone().unwrap_or_default();
        let rewards = match request.activity_id {
            POINTS | PAST_MAP_POINTS | PAST_POINTS => {
                configured_rewards(data, &mut event, request, now)
            }
            _ => purchase(data, &mut event, request, &inventory, &mut ledger),
        }
        .ok_or(())?;
        let mut ships = Vec::new();
        for reward in &rewards {
            match reward.r#type {
                1 | 2 => {
                    ledger = inventory
                        .grant(
                            &ledger,
                            &[Drop {
                                kind: DropKind::from_lua(reward.r#type),
                                id: reward.id,
                                count: u64::from(reward.number),
                            }],
                        )
                        .map_err(|_| ())?;
                }
                3 => {
                    crate::gm::equipment::add(ctx, doc, reward.id, reward.number).ok_or(())?;
                }
                4 => {
                    for _ in 0..reward.number {
                        ships.push(reward_ship(ctx, doc, reward.id).ok_or(())?);
                    }
                }
                8 if reward.id == 68704 => {
                    let login =
                        Sc13001::decode(snapshot.payload(13001).ok_or(())?).map_err(|_| ())?;
                    let time = doc.chapter_auto_time.get_or_insert(
                        crate::chapter::auto_time::initial(&login, u64::from(now / 86_400))
                            .ok_or(())?,
                    );
                    if let Some(ticket) = time
                        .tickets
                        .iter_mut()
                        .find(|ticket| ticket.kind == 1 && ticket.expires == event.ends)
                    {
                        ticket.count += reward.number;
                    } else {
                        time.tickets.push(crate::chapter::auto_time::Ticket {
                            kind: 1,
                            expires: event.ends,
                            count: reward.number,
                        });
                    }
                }
                _ => return Err(()),
            }
        }
        doc.inventory = Some(ledger);
        let info = event.info(request.activity_id);
        *doc.gm_event
            .as_mut()
            .and_then(|state| state.event_mut(event_id))
            .ok_or(())? = event;
        Ok((rewards, ships, info))
    })?;
    let Ok((award_list, ship_list, activity_info)) = stored else {
        return Some(fail.into());
    };
    let mut reply = Reply::from(Sc11203 {
        award_list,
        ..Default::default()
    });
    if !ship_list.is_empty() {
        reply = reply.with_push(12042, &Sc12042 { ship_list });
    }
    reply = reply.with_push(11201, &Sc11201 { activity_info });
    Some(reply)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn activity_windows_and_point_counters_are_independent() {
        let event = EventState {
            starts: 10,
            ends: 20,
            past: BTreeMap::from([
                (
                    PAST_MAP,
                    EventState {
                        starts: 10,
                        ends: 30,
                        ..Default::default()
                    },
                ),
                (
                    PAST_POINTS,
                    EventState {
                        starts: 10,
                        ends: 30,
                        ..Default::default()
                    },
                ),
            ]),
            ..Default::default()
        };
        let mut doc = PlayerDocument {
            gm_event: Some(event),
            ..Default::default()
        };
        assert!(chapter_is_open(&doc, 2070001, 15));
        assert!(!chapter_is_open(&doc, 2070001, 20));
        assert!(chapter_is_open(&doc, 2060001, 20));

        let (_, wind_fog) = award_points(&mut doc, 15, 2070001).unwrap();
        let (_, shadow_city) = award_points(&mut doc, 15, 2060002).unwrap();
        let (_, shinano) = award_points(&mut doc, 15, 103).unwrap();
        assert_eq!((wind_fog.id, wind_fog.data1), (POINTS, Some(30)));
        assert_eq!(
            (shadow_city.id, shadow_city.data1),
            (PAST_MAP_POINTS, Some(60))
        );
        assert_eq!((shinano.id, shinano.data1), (PAST_POINTS, Some(20)));

        let state = doc.gm_event.as_ref().unwrap();
        let payload = Sc11200::default().encode_to_vec();
        let projected =
            Sc11200::decode(project(&payload, state, 20, None).unwrap().as_slice()).unwrap();
        assert!(!projected.activity_list.iter().any(|info| info.id == POINTS));
        for expected in [shadow_city, shinano] {
            assert!(projected.activity_list.contains(&expected));
        }
    }
}
