use crate::{
    gamedata::{self, GameData},
    gm,
    inventory::{Drop, DropKind, Inventory},
    player::document::PlayerDocument,
    proto::{
        Activityinfo, Cs11202, Dropinfo, Sc11101, Sc11200, Sc11201, Sc11203, Sc12042, Sc13001,
        Shipinfo,
    },
    router::{Commander, Ctx, Reply},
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
pub(crate) const ACTIVITIES: [u32; 7] = [STAGES, 51602, 51603, POINTS, SHOP, 51611, BUILD];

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
}

impl EventState {
    pub(crate) fn valid(&self) -> bool {
        self.spent <= self.points && self.claimed.len() <= 100 && self.purchases.len() <= 100
    }

    pub(crate) fn open(&self, now: u32) -> bool {
        self.starts <= now && now < self.ends
    }

    fn info(&self, id: u32) -> Activityinfo {
        let mut info = Activityinfo {
            id,
            stop_time: self.ends,
            ..Default::default()
        };
        match id {
            POINTS => {
                info.data1 = Some(self.points);
                info.data2 = Some(self.starts);
                info.data4 = Some(self.points - self.spent);
                info.data1_list = self.claimed.iter().copied().collect();
            }
            SHOP => {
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

pub(crate) fn event_name(data: &GameData) -> Option<&str> {
    let title = data
        .world_config("expedition_data_by_map", FIRST_MAP)?
        .get("name")?
        .as_str()?;
    title.split(['・', '|']).next()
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
    let Some(name) = event_name(data).filter(|_| {
        ACTIVITIES
            .iter()
            .all(|id| data.activity_template(*id).is_some())
    }) else {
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
    let exact = name.eq_ignore_ascii_case(key) || id.is_some_and(|id| ACTIVITIES.contains(&id));
    if verb == "list" {
        let matches =
            name.to_lowercase().contains(&key.to_lowercase()) || STAGES.to_string().contains(key);
        return gm::name_matches(
            ctx,
            &if matches {
                vec![(STAGES, name)]
            } else {
                Vec::new()
            },
            0,
        );
    }
    let Some(days) = days.filter(|_| exact && matches!(verb, "on" | "off")) else {
        return gm::response(1, gm::invalid(ctx));
    };
    gm::change(ctx, commander, |doc| {
        let now = ctx.clock.unix_seconds();
        let event = doc.gm_event.get_or_insert_with(EventState::default);
        let label = if verb == "on" {
            if !event.open(now) {
                *event = EventState {
                    starts: now,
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
        let mut reply = gm::response(0, format!("{label} {STAGES} {name}"));
        if let Some(baseline) = ctx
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
        for id in ACTIVITIES {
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
        !ACTIVITIES.contains(&info.id)
            && !(open && data.is_some_and(|data| conflicting_build(data, info.id)))
    });
    if open {
        message
            .activity_list
            .extend(ACTIVITIES.map(|id| state.info(id)));
    }
    Some(message.encode_to_vec())
}

pub(crate) fn chapter_is_open(doc: &PlayerDocument, chapter: u32, now: u32) -> bool {
    !is_event_chapter(chapter) || doc.gm_event.as_ref().is_some_and(|event| event.open(now))
}

fn is_event_chapter(chapter: u32) -> bool {
    matches!(chapter, 2070001..=2070006 | 2070041 | 2070051 | 2070052)
}

pub(crate) fn award_points(doc: &mut PlayerDocument, now: u32, chapter: u32) -> Option<Dropinfo> {
    let event = doc
        .gm_event
        .as_mut()
        .filter(|event| event.open(now) && is_event_chapter(chapter))?;
    let number = match chapter {
        2070001..=2070006 => 30 * (chapter - 2070000),
        2070041 => 800,
        _ => return None,
    };
    event.points += number;
    Some(Dropinfo {
        r#type: 8,
        id: POINT_ITEM,
        number,
    })
}

fn number(row: &Value, field: &str) -> Option<u32> {
    u32::try_from(row.get(field)?.as_u64()?).ok()
}

fn configured_rewards(
    data: &GameData,
    event: &mut EventState,
    request: &Cs11202,
) -> Option<Vec<Dropinfo>> {
    let threshold = request.arg1?;
    let config = data.world_config("activity_event_pt", POINTS)?;
    let targets = config.get("target")?.as_array()?;
    let drops = config.get("drop_client")?.as_array()?;
    if !matches!(request.cmd, 1 | 4)
        || threshold > event.points
        || !targets
            .iter()
            .any(|target| target.as_u64() == Some(u64::from(threshold)))
    {
        return None;
    }
    let mut rewards = Vec::new();
    for (target, drop) in targets.iter().zip(drops) {
        let target = u32::try_from(target.as_u64()?).ok()?;
        if target > threshold
            || request.cmd == 1 && target != threshold
            || event.claimed.contains(&target)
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

fn purchase(data: &GameData, event: &mut EventState, request: &Cs11202) -> Option<Vec<Dropinfo>> {
    let id = request.arg1?;
    let count = request.arg2.filter(|count| *count > 0)?;
    let goods = data.world_config("activity_shop_template", id)?;
    if number(goods, "activity")? != SHOP || number(goods, "resource_type")? != POINT_ITEM {
        return None;
    }
    let cost = number(goods, "resource_num")?.checked_mul(count)?;
    let bought = event.purchases.entry(id).or_default();
    let limit = number(goods, "num_limit")?;
    if (limit != 0 && bought.checked_add(count)? > limit) || cost > event.points - event.spent {
        return None;
    }
    *bought += count;
    event.spent += cost;
    Some(vec![Dropinfo {
        r#type: number(goods, "commodity_type")?,
        id: number(goods, "commodity_id")?,
        number: number(goods, "num")?.checked_mul(count)?,
    }])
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
    let mut config = crate::ship_grant::GrantConfig::default();
    config.ships.mode = crate::ship_grant::ShipMode::Groups;
    config.ships.groups = vec![template.group_type];
    config.level = crate::ship_grant::Maximum::Value(1);
    config.intimacy = crate::ship_grant::Maximum::Value(0);
    config.oath = false;
    config.retrofit = crate::ship_grant::Retrofit::None;
    config.strength = crate::ship_grant::Retrofit::None;
    config.id_offset = id - template.group_type;
    config.create_time = ctx.clock.unix_seconds();
    let ship = crate::ship_grant::build_one(data, &config, template_id)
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
    if !matches!(request.activity_id, POINTS | SHOP | BUILD) {
        return None;
    }
    let fail = Sc11203 {
        result: 1,
        ..Default::default()
    };
    let now = ctx.clock.unix_seconds();
    let state = ctx.player_state?;
    let data = ctx.gamedata?;
    if !state.read(Some(commander.0), |doc| {
        doc.gm_event.as_ref().is_some_and(|event| event.open(now))
    })? {
        return Some(fail.into());
    }
    if request.activity_id == BUILD {
        if request.cmd != 1 || request.arg2 == Some(1) {
            return Some(fail.into());
        }
        let build = crate::ship_build_retire::build_activity(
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
            .clone()
            .filter(|event| event.open(now))
            .ok_or(())?;
        let rewards = match request.activity_id {
            POINTS => configured_rewards(data, &mut event, request),
            _ => purchase(data, &mut event, request),
        }
        .ok_or(())?;
        let mut ledger = doc.inventory.clone().unwrap_or_default();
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
                    crate::gm_equipment::add(ctx, doc, reward.id, reward.number).ok_or(())?;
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
                        crate::chapter_auto_time::initial(&login, u64::from(now / 86_400))
                            .ok_or(())?,
                    );
                    if let Some(ticket) = time
                        .tickets
                        .iter_mut()
                        .find(|ticket| ticket.kind == 1 && ticket.expires == event.ends)
                    {
                        ticket.count += reward.number;
                    } else {
                        time.tickets.push(crate::chapter_auto_time::Ticket {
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
        doc.gm_event = Some(event);
        Ok((rewards, ships))
    })?;
    let Ok((award_list, ship_list)) = stored else {
        return Some(fail.into());
    };
    let mut reply = Reply::from(Sc11203 {
        award_list,
        ..Default::default()
    });
    if !ship_list.is_empty() {
        reply = reply.with_push(12042, &Sc12042 { ship_list });
    }
    Some(reply)
}
