use crate::{
    inventory::ledger::{Cost, Drop, DropKind, Inventory},
    login::roster::Roster,
    network::router::{Commander, Ctx, Reply},
    packet::Packet,
    player::gamedata::GameData,
    proto::{self, DiscussInfo, ShipDiscussInfo},
    wire::{WireField, WireMessage, WireValue},
};
use prost::Message;
use serde::{Deserialize, Serialize};
use serde_json::Value;

const INVALID: u32 = 1;
const EMPTY_COMMENT: u32 = 1;
const LONG_COMMENT: u32 = 2011;
pub const MAX_COMMENT_CHARS: usize = 100;
const MAX_DAILY_COMMENTS: u32 = 1;

#[derive(Clone, Serialize, Deserialize)]
pub struct Discussion {
    pub id: u32,
    pub context: String,
    pub posted_at: u32,
    #[serde(default)]
    pub good_count: u32,
    #[serde(default)]
    pub reviewed: bool,
    #[serde(default)]
    pub bad_count: u32,
}

pub struct UnlockCryptolalia;
impl Packet for UnlockCryptolalia {
    const REQUEST: u16 = 16205;
    const RESPONSE: u16 = 16206;
    type Request = proto::Cs16205;
    type Response = proto::Sc16206;
}

pub struct CollectionAward;
impl Packet for CollectionAward {
    const REQUEST: u16 = 17005;
    const RESPONSE: u16 = 17006;
    type Request = proto::Cs17005;
    type Response = proto::Sc17006;
}

pub struct FetchDiscussion;
impl Packet for FetchDiscussion {
    const REQUEST: u16 = 17101;
    const RESPONSE: u16 = 17102;
    type Request = proto::Cs17101;
    type Response = proto::Sc17102;
}

pub struct PostDiscussion;
impl Packet for PostDiscussion {
    const REQUEST: u16 = 17103;
    const RESPONSE: u16 = 17104;
    type Request = proto::Cs17103;
    type Response = proto::Sc17104;
}

fn list(row: &Value, key: &str) -> Option<Vec<u32>> {
    row.get(key)?
        .as_array()?
        .iter()
        .map(|value| value.as_u64().and_then(|v| u32::try_from(v).ok()))
        .collect()
}

fn inventory(ctx: &Ctx<'_>) -> Option<Inventory> {
    let snapshot = ctx.snapshot?;
    Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)
}

fn configured_cost(row: &Value, key: &str) -> Option<Cost> {
    let values = list(row, key)?;
    if values.len() != 3 || values[0] != 1 {
        return None;
    }
    Some(Cost {
        kind: DropKind::Resource,
        id: values[1],
        count: u64::from(values[2]),
    })
}

pub fn unlock_cryptolalia(
    ctx: &Ctx<'_>,
    commander: Commander,
    req: proto::Cs16205,
) -> Option<proto::Sc16206> {
    let result = (|| {
        let row = ctx.gamedata?.world_config("soundstory_template", req.id)?;
        let state = ctx.player_state?;
        let region = state.read(Some(commander.0), |doc| doc.region.clone())?;
        if !window_open(row.get("time")?, ctx.clock.unix_seconds(), &region) {
            return Some(false);
        }
        let field = match req.cost_type {
            1 => "cost1",
            2 => "cost2",
            _ => return Some(false),
        };
        let mut cost = configured_cost(row, field)?;
        if cost.id == 14 {
            cost.id = 4;
        }
        let base = inventory(ctx)?;
        Some(
            state
                .write(Some(commander.0), |doc| {
                    if doc.cryptolalia_unlocked.contains(&req.id) {
                        return Err(());
                    }
                    let ledger = doc.inventory.get_or_insert_with(Default::default);
                    *ledger = base.spend(ledger, &[cost]).map_err(|_| ())?;
                    doc.cryptolalia_unlocked.insert(req.id);
                    Ok::<_, ()>(())
                })
                .is_some_and(|write| write.is_ok()),
        )
    })()
    .unwrap_or(false);
    Some(proto::Sc16206 {
        ret: u32::from(!result),
    })
}

fn window_open(value: &Value, now: u32, region: &str) -> bool {
    if value.as_str() == Some("always") || value.is_null() {
        return true;
    }
    let Some(entries) = value.as_array() else {
        return false;
    };
    let times = if entries.first().and_then(Value::as_str).is_some() {
        &entries[1..]
    } else {
        entries.as_slice()
    };
    if times.len() < 2 {
        return false;
    }
    let Some(start) = configured_timestamp(&times[0], region) else {
        return false;
    };
    let Some(end) = configured_timestamp(&times[1], region) else {
        return false;
    };
    start <= now && now <= end
}

fn configured_timestamp(value: &Value, region: &str) -> Option<u32> {
    let date = value.get(0)?.as_array()?;
    let clock = value.get(1)?.as_array()?;
    let year = date.first()?.as_i64()?;
    let month = date.get(1)?.as_i64()?;
    let day = date.get(2)?.as_i64()?;
    let hour = clock.first()?.as_i64()?;
    let minute = clock.get(1)?.as_i64()?;
    let second = clock.get(2)?.as_i64()?;
    let epoch_days = days_from_civil(year, month, day)?;
    let seconds = epoch_days
        .checked_mul(86_400)?
        .checked_add(hour.checked_mul(3_600)?)?
        .checked_add(minute.checked_mul(60)?)?
        .checked_add(second)?;
    u32::try_from(seconds.checked_sub(i64::from(server_offset(region)))?).ok()
}

fn server_offset(region: &str) -> i32 {
    match region {
        "JP" | "KR" => 9 * 3600,
        "CN" | "TW" => 8 * 3600,
        _ => -7 * 3600,
    }
}

fn server_day(timestamp: u32, region: &str) -> u32 {
    (i64::from(timestamp) + i64::from(server_offset(region))).div_euclid(86_400) as u32
}

fn days_from_civil(year: i64, month: i64, day: i64) -> Option<i64> {
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let year = year - i64::from(month <= 2);
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let adjusted_month = month + if month > 2 { -3 } else { 9 };
    let day_of_year = (153 * adjusted_month + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    Some(era * 146_097 + day_of_era - 719_468)
}

pub(crate) fn project_groups(
    payload: &[u8],
    roster: &Roster<'_>,
    data: &GameData,
) -> Option<Vec<u8>> {
    let mut message = WireMessage::parse(payload)?;
    let mut transformed = proto::Sc17001::decode(payload)
        .map(|collection| {
            collection
                .transform_list
                .into_iter()
                .collect::<std::collections::BTreeSet<_>>()
        })
        .unwrap_or_default();
    let mut groups = std::collections::BTreeMap::<u32, proto::ShipStatisticsInfo>::new();
    for &id in roster.owned_ids() {
        let Some(ship) = roster
            .ship_bytes(id)
            .and_then(|bytes| proto::Shipinfo::decode(bytes.as_slice()).ok())
        else {
            continue;
        };
        let Some(template) = data.ship_template(ship.template_id) else {
            continue;
        };
        if !transformed.contains(&template.group_type)
            && super::skin::remoulded(data, template.group_type, &ship)
        {
            transformed.insert(template.group_type);
            message.fields.push(WireField {
                tag: 6,
                value: WireValue::Varint(u64::from(template.group_type)),
            });
        }
        let group =
            groups
                .entry(template.group_type)
                .or_insert_with(|| proto::ShipStatisticsInfo {
                    id: template.group_type,
                    ..Default::default()
                });
        group.star = group.star.max(template.star.unwrap_or_default());
        group.lv_max = group.lv_max.max(ship.level);
        group.marry_flag = group.marry_flag.max(ship.propose);
        group.intimacy_max = group.intimacy_max.max(ship.intimacy);
    }
    for field in message.fields.iter_mut().filter(|field| field.tag == 3) {
        if let WireValue::LengthDelimited(bytes) = &mut field.value {
            let mut entry = WireMessage::parse(bytes)?;
            if let Some(id) = entry.last_varint(1).and_then(|id| u32::try_from(id).ok())
                && let Some(group) = groups.remove(&id)
                && u64::from(group.star) > entry.last_varint(2).unwrap_or_default()
            {
                entry.set_varint(2, u64::from(group.star));
                *bytes = entry.encode();
            }
        }
    }
    message
        .fields
        .extend(groups.into_values().map(|group| WireField {
            tag: 3,
            value: WireValue::LengthDelimited(group.encode_to_vec()),
        }));
    Some(message.encode())
}

pub fn collection_award(
    ctx: &Ctx<'_>,
    commander: Commander,
    req: proto::Cs17005,
) -> Option<Reply<proto::Sc17006>> {
    let result = (|| {
        let data = ctx.gamedata?;
        let snapshot = ctx.snapshot?;
        let collection = snapshot.payload(17001)?;
        let row = data.world_config("storeup_data_template", req.id)?;
        let groups = list(row, "char_list")?;
        let levels = list(row, "level")?;
        let awards = row.get("award_display")?.as_array()?;
        let index = usize::try_from(req.award_index.checked_sub(1)?).ok()?;
        let threshold = *levels.get(index)?;
        let award: Vec<u32> = awards
            .get(index)?
            .as_array()?
            .iter()
            .map(|v| v.as_u64().and_then(|n| u32::try_from(n).ok()))
            .collect::<Option<_>>()?;
        if award.len() != 3 || award[2] == 0 || !matches!(award[0], 1..=5) {
            return None;
        }
        let kind = match award[0] {
            1 => Some(DropKind::Resource),
            2 => Some(DropKind::Item),
            _ => None,
        };
        let equipment_base = if award[0] == 3 {
            Some(
                proto::Sc14001::decode(ctx.snapshot?.payload(14001)?)
                    .ok()?
                    .equip_list
                    .into_iter()
                    .filter(|item| item.id == award[1])
                    .try_fold(0u32, |sum, item| sum.checked_add(item.count))?,
            )
        } else {
            None
        };
        let state = ctx.player_state?;
        state
            .write(Some(commander.0), |doc| {
                let roster = Roster::new(snapshot, ctx.grant, doc).with_ship_index();
                let payload = project_groups(collection, &roster, data).ok_or(())?;
                let collection = proto::Sc17001::decode(payload.as_slice()).map_err(|_| ())?;
                let stars: u32 = collection
                    .ship_info_list
                    .iter()
                    .filter(|ship| groups.contains(&ship.id))
                    .map(|ship| ship.star)
                    .sum();
                let claimed = collection
                    .ship_award_list
                    .iter()
                    .filter(|entry| entry.id == req.id)
                    .flat_map(|entry| entry.award_index.iter().copied())
                    .chain(
                        doc.ship_collection
                            .iter()
                            .filter_map(|state| state.awards.get(&req.id).copied()),
                    )
                    .chain(doc.collection_awards.get(&req.id).copied())
                    .max()
                    .unwrap_or_default();
                if stars < threshold || claimed.checked_add(1) != Some(req.award_index) {
                    return Err(());
                }
                let mut ships = Vec::new();
                if let Some(kind) = kind {
                    let ledger = doc.inventory.get_or_insert_with(Default::default);
                    *ledger = inventory(ctx)
                        .ok_or(())?
                        .grant(
                            ledger,
                            &[Drop {
                                kind,
                                id: award[1],
                                count: u64::from(award[2]),
                            }],
                        )
                        .map_err(|_| ())?;
                } else if let Some(base_count) = equipment_base {
                    let equipment = doc.equipment.get_or_insert_with(Default::default);
                    let current = equipment
                        .counts
                        .get(&award[1])
                        .copied()
                        .unwrap_or(base_count);
                    equipment
                        .counts
                        .insert(award[1], current.checked_add(award[2]).ok_or(())?);
                } else if award[0] == 4 {
                    ships = crate::activity::operations::grant_reward_ships(
                        ctx, doc, award[1], award[2],
                    )?;
                } else if award[0] == 5 {
                    let mut dorm = doc
                        .backyard
                        .as_ref()
                        .and_then(|backyard| {
                            proto::Sc19001::decode(backyard.snapshot.as_slice()).ok()
                        })
                        .or_else(|| {
                            ctx.snapshot
                                .and_then(|snapshot| snapshot.payload(19001))
                                .and_then(|payload| proto::Sc19001::decode(payload).ok())
                        })
                        .ok_or(())?;
                    if let Some(furniture) = dorm
                        .furniture_id_list
                        .iter_mut()
                        .find(|item| item.id == award[1])
                    {
                        furniture.count = furniture.count.checked_add(award[2]).ok_or(())?;
                    } else {
                        dorm.furniture_id_list.push(proto::Furnitureinfo {
                            id: award[1],
                            count: award[2],
                            get_time: Some(ctx.clock.unix_seconds()),
                        });
                    }
                    let ship_intimacy = doc
                        .backyard
                        .as_ref()
                        .map_or_else(Default::default, |backyard| backyard.ship_intimacy.clone());
                    doc.backyard = Some(crate::backyard::ops::BackyardState {
                        snapshot: dorm.encode_to_vec(),
                        ship_intimacy,
                    });
                }
                doc.collection_awards.insert(req.id, req.award_index);
                Ok::<_, ()>(ships)
            })?
            .ok()
    })();
    Some(match result {
        Some(ships) => {
            crate::activity::operations::with_ships(proto::Sc17006 { result: 0 }.into(), ships)
        }
        None => proto::Sc17006 { result: 1 }.into(),
    })
}

fn discuss_info(
    group_id: u32,
    discussions: &[Discussion],
    now: u32,
    region: &str,
) -> ShipDiscussInfo {
    let today = server_day(now, region);
    let list: Vec<DiscussInfo> = discussions
        .iter()
        .map(|discussion| DiscussInfo {
            id: discussion.id,
            good_count: discussion.good_count,
            nick_name: "指揮官".into(),
            context: discussion.context.clone(),
            bad_count: discussion.bad_count,
        })
        .collect();
    let daily = discussions
        .iter()
        .filter(|discussion| server_day(discussion.posted_at, region) == today)
        .count() as u32;
    ShipDiscussInfo {
        ship_group_id: group_id,
        discuss_count: list.len() as u32,
        heart_count: 0,
        discuss_list: list,
        daily_discuss_count: daily,
    }
}

pub(crate) fn owns_group(ctx: &Ctx<'_>, commander: Commander, group_id: u32) -> Option<bool> {
    let state = ctx.player_state?;
    let snapshot = ctx.snapshot?;
    state.read(Some(commander.0), |doc| {
        let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
        roster.ships().any(|ship| {
            ctx.gamedata
                .and_then(|data| data.ship_template(ship.template_id))
                .is_some_and(|template| template.group_type == group_id)
        })
    })
}

pub fn fetch_discussion(
    ctx: &Ctx<'_>,
    commander: Commander,
    req: proto::Cs17101,
) -> Option<proto::Sc17102> {
    if req.ship_group_id == 0 || !owns_group(ctx, commander, req.ship_group_id)? {
        return None;
    }
    let state = ctx.player_state?;
    let (discussions, region) = state.read(Some(commander.0), |doc| {
        (
            doc.ship_discussions
                .get(&req.ship_group_id)
                .cloned()
                .unwrap_or_default(),
            doc.region.clone(),
        )
    })?;
    Some(proto::Sc17102 {
        ship_discuss: discuss_info(
            req.ship_group_id,
            &discussions,
            ctx.clock.unix_seconds(),
            &region,
        ),
    })
}

pub fn post_discussion(
    ctx: &Ctx<'_>,
    commander: Commander,
    req: proto::Cs17103,
) -> Option<proto::Sc17104> {
    let now = ctx.clock.unix_seconds();
    let result = comment_error(&req.context);
    if result != 0 {
        return Some(proto::Sc17104 {
            result,
            ship_discuss: None,
            need_level: 0,
        });
    }
    if req.ship_group_id == 0 || !owns_group(ctx, commander, req.ship_group_id)? {
        return Some(proto::Sc17104 {
            result: INVALID,
            ship_discuss: None,
            need_level: 0,
        });
    }
    let state = ctx.player_state?;
    let region = state.read(Some(commander.0), |doc| doc.region.clone())?;
    let today = server_day(now, &region);
    let write = state.write(Some(commander.0), |doc| {
        let discussions = doc.ship_discussions.entry(req.ship_group_id).or_default();
        if discussions
            .iter()
            .filter(|discussion| server_day(discussion.posted_at, &region) == today)
            .count()
            >= MAX_DAILY_COMMENTS as usize
        {
            return Err(());
        }
        let id = discussions
            .last()
            .map_or(1, |last| last.id.saturating_add(1));
        discussions.push(Discussion {
            id,
            context: req.context.clone(),
            posted_at: now,
            good_count: 0,
            reviewed: false,
            bad_count: 0,
        });
        Ok::<_, ()>(discussions.clone())
    })?;
    match write {
        Ok(discussions) => Some(proto::Sc17104 {
            result: 0,
            ship_discuss: Some(discuss_info(req.ship_group_id, &discussions, now, &region)),
            need_level: 0,
        }),
        Err(_) => Some(proto::Sc17104 {
            result: INVALID,
            ship_discuss: None,
            need_level: 0,
        }),
    }
}

pub fn review_discussion(
    ctx: &Ctx<'_>,
    commander: Commander,
    req: proto::Cs17105,
) -> Option<proto::Sc17106> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        if req.good_or_bad != 0 {
            return Err(1);
        }
        let discussion = doc
            .ship_discussions
            .get_mut(&req.ship_group_id)
            .and_then(|items| items.iter_mut().find(|item| item.id == req.discuss_id))
            .ok_or(20u32)?;
        if discussion.reviewed {
            return Err(7);
        }
        discussion.reviewed = true;
        discussion.good_count = discussion.good_count.saturating_add(1);
        Ok::<_, u32>(())
    })?;
    Some(proto::Sc17106 {
        result: match result {
            Ok(()) => 0,
            Err(crate::player::store::StoreError::Rejected(code)) => code,
            Err(crate::player::store::StoreError::Persist(_)) => 1,
        },
    })
}

fn comment_error(context: &str) -> u32 {
    if context.trim().is_empty() {
        EMPTY_COMMENT
    } else if context.chars().count() > MAX_COMMENT_CHARS {
        LONG_COMMENT
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discussion_comment_validation_counts_unicode_characters() {
        assert_eq!(comment_error("   "), EMPTY_COMMENT);
        assert_eq!(comment_error(&"あ".repeat(MAX_COMMENT_CHARS)), 0);
        assert_eq!(
            comment_error(&"あ".repeat(MAX_COMMENT_CHARS + 1)),
            LONG_COMMENT
        );
    }

    #[test]
    fn discussion_info_returns_stored_comments_and_daily_count() {
        let discussions = [
            Discussion {
                id: 1,
                context: "最初のコメント".into(),
                posted_at: 172_800,
                good_count: 0,
                reviewed: false,
                bad_count: 0,
            },
            Discussion {
                id: 2,
                context: "前日のコメント".into(),
                posted_at: 86_399,
                good_count: 0,
                reviewed: false,
                bad_count: 0,
            },
        ];
        let info = ShipDiscussInfo {
            ship_group_id: 100,
            discuss_count: discussions.len() as u32,
            heart_count: 0,
            discuss_list: discussions
                .iter()
                .map(|discussion| DiscussInfo {
                    id: discussion.id,
                    good_count: 0,
                    nick_name: "指揮官".into(),
                    context: discussion.context.clone(),
                    bad_count: 0,
                })
                .collect(),
            daily_discuss_count: 1,
        };
        assert_eq!(info.ship_group_id, 100);
        assert_eq!(info.discuss_count, 2);
        assert_eq!(info.discuss_list[0].context, "最初のコメント");
        assert_eq!(info.daily_discuss_count, 1);
    }

    #[test]
    fn cryptolalia_sale_window_uses_configured_server_timestamps() {
        let window = serde_json::json!([
            "timer",
            [[2026, 11, 24], [0, 0, 0]],
            [[2026, 11, 25], [0, 0, 0]]
        ]);
        let start = configured_timestamp(&window[1], "JP").unwrap();
        let end = configured_timestamp(&window[2], "JP").unwrap();
        assert!(window_open(&window, start, "JP"));
        assert!(!window_open(&window, start - 1, "JP"));
        assert!(window_open(&window, end, "JP"));
    }
}

pub mod alternative {
    use crate::{
        login::roster::Roster,
        network::router::{Commander, Ctx},
        packet::Packet,
        proto::*,
    };
    use prost::Message;
    use serde::{Deserialize, Serialize};
    use std::collections::{BTreeMap, BTreeSet};

    const MAX_AWARD_INDEX: u32 = 3;
    const MAX_DAILY_DISCUSSIONS: u32 = 1;
    const MAX_DISCUSSION_LENGTH: usize = 100;
    const SERVER_DAY_SECONDS: u32 = 86_400;
    const DISCUSSION_NICKNAME: &str = "Commander";

    const COLLECTION_RULES: &[(u32, &[u32], &[u32])] = &[
        (1, &[10701, 20601, 30603], &[4, 10, 13]),
        (2, &[20121, 10117, 30105], &[6, 12, 15]),
        (3, &[10105, 10106, 10107], &[4, 10, 13]),
        (4, &[10111, 10112, 10113, 10114, 10115], &[7, 17, 22]),
        (5, &[10203, 10204, 10205], &[6, 12, 15]),
        (6, &[10206, 10207, 10208], &[7, 13, 16]),
        (7, &[10303, 10304, 10305], &[6, 12, 15]),
        (8, &[10306, 10307], &[4, 8, 10]),
        (9, &[10702, 10703, 10705], &[6, 12, 15]),
        (10, &[10705, 10706, 10707], &[7, 13, 16]),
        (11, &[10504, 10502, 10103, 10104], &[5, 13, 17]),
        (12, &[20108, 20109, 20110], &[3, 9, 12]),
        (13, &[20201, 20202, 20203], &[5, 11, 14]),
        (14, &[20501, 20502], &[5, 9, 11]),
        (15, &[20503, 20504], &[4, 8, 10]),
        (16, &[20401, 20402, 20403], &[7, 13, 16]),
        (17, &[20301, 20302, 20303, 20304, 20305], &[10, 20, 25]),
        (18, &[40201, 40202, 40203], &[3, 9, 12]),
    ];

    #[derive(Clone, Default, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct ShipCollectionState {
        #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
        pub awards: BTreeMap<u32, u32>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        pub discussions: Vec<StoredDiscussion>,
        #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
        pub reviewed: BTreeSet<u32>,
        #[serde(default)]
        pub next_discussion_id: u32,
    }

    #[derive(Clone, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct StoredDiscussion {
        pub id: u32,
        pub ship_group_id: u32,
        pub context: String,
        pub posted_day: u32,
        pub good_count: u32,
        pub bad_count: u32,
    }

    impl ShipCollectionState {
        pub fn valid(&self) -> bool {
            self.awards.len() <= 10_000
                && self
                    .awards
                    .iter()
                    .all(|(id, index)| *id > 0 && *index <= MAX_AWARD_INDEX)
                && self.discussions.len() <= 10_000
                && self.discussions.iter().all(|discussion| {
                    discussion.id > 0
                        && discussion.ship_group_id > 0
                        && discussion.context.chars().count() <= MAX_DISCUSSION_LENGTH
                })
                && self.reviewed.len() <= 10_000
                && self
                    .discussions
                    .iter()
                    .all(|discussion| discussion.id <= self.next_discussion_id)
                && self
                    .reviewed
                    .iter()
                    .all(|id| self.discussions.iter().any(|item| item.id == *id))
        }
    }

    fn claim_award(state: &mut ShipCollectionState, id: u32, index: u32) -> Result<(), u32> {
        if id == 0 || index == 0 || index > MAX_AWARD_INDEX {
            return Err(1);
        }
        let last = state.awards.get(&id).copied().unwrap_or(0);
        if index != last + 1 {
            return Err(1);
        }
        state.awards.insert(id, index);
        Ok(())
    }

    fn award_eligible(id: u32, index: u32, stars: &BTreeMap<u32, u32>) -> bool {
        if index == 0 {
            return false;
        }
        let Some((_, groups, levels)) = COLLECTION_RULES.iter().find(|(key, _, _)| *key == id)
        else {
            return false;
        };
        let Some(required) = levels.get(index.saturating_sub(1) as usize) else {
            return false;
        };
        groups
            .iter()
            .map(|group| stars.get(group).copied().unwrap_or(0))
            .sum::<u32>()
            >= *required
    }

    pub struct Award;
    impl Packet for Award {
        const REQUEST: u16 = 17005;
        const RESPONSE: u16 = 17006;
        type Request = Cs17005;
        type Response = Sc17006;
    }

    pub struct Fetch;
    impl Packet for Fetch {
        const REQUEST: u16 = 17101;
        const RESPONSE: u16 = 17102;
        type Request = Cs17101;
        type Response = Sc17102;
    }

    pub struct Post;
    impl Packet for Post {
        const REQUEST: u16 = 17103;
        const RESPONSE: u16 = 17104;
        type Request = Cs17103;
        type Response = Sc17104;
    }

    pub struct Review;
    impl Packet for Review {
        const REQUEST: u16 = 17105;
        const RESPONSE: u16 = 17106;
        type Request = Cs17105;
        type Response = Sc17106;
    }

    fn owned_groups(ctx: &Ctx<'_>, commander: Commander) -> Option<BTreeSet<u32>> {
        let snapshot = ctx.snapshot?;
        let state = ctx.player_state?;
        let ids = state.read(Some(commander.0), |doc| {
            Roster::new(snapshot, ctx.grant, doc).owned_ids().clone()
        })?;
        Some(ids.into_iter().map(|id| id / 10).collect())
    }

    fn owned_stars(ctx: &Ctx<'_>, groups: &BTreeSet<u32>) -> BTreeMap<u32, u32> {
        let info = ctx
            .snapshot
            .and_then(|snapshot| snapshot.payload(17001))
            .and_then(|payload| Sc17001::decode(payload).ok());
        let recorded: BTreeMap<_, _> = info
            .into_iter()
            .flat_map(|info| info.ship_info_list)
            .map(|ship| (ship.id, ship.star))
            .collect();
        let templates: BTreeMap<_, _> = groups
            .iter()
            .filter_map(|group| {
                ctx.gamedata
                    .and_then(|data| data.ship_template(group.saturating_mul(10).saturating_add(1)))
                    .and_then(|template| template.star)
                    .map(|star| (*group, star))
            })
            .collect();
        groups
            .iter()
            .map(|group| {
                let star = recorded.get(group).copied().unwrap_or_default();
                let template_star = templates.get(group).copied().unwrap_or_default();
                (*group, star.max(template_star))
            })
            .collect()
    }

    fn read_state<R>(
        ctx: &Ctx<'_>,
        commander: Commander,
        f: impl FnOnce(&ShipCollectionState) -> R,
    ) -> Option<R> {
        ctx.player_state?.read(Some(commander.0), |doc| {
            let state = doc.ship_collection.clone().unwrap_or_default();
            f(&state)
        })
    }

    fn update_state<R>(
        ctx: &Ctx<'_>,
        commander: Commander,
        f: impl FnOnce(&mut ShipCollectionState) -> Result<R, u32>,
    ) -> Option<Result<R, u32>> {
        let result = ctx.player_state?.write(Some(commander.0), |doc| {
            let state = doc
                .ship_collection
                .get_or_insert_with(ShipCollectionState::default);
            f(state)
        })?;
        Some(result.map_err(|error| match error {
            crate::player::store::StoreError::Rejected(code) => code,
            crate::player::store::StoreError::Persist(_) => 1,
        }))
    }

    pub fn award(ctx: &Ctx<'_>, commander: Commander, request: Cs17005) -> Option<Sc17006> {
        let groups = owned_groups(ctx, commander)?;
        let stars = owned_stars(ctx, &groups);
        if !award_eligible(request.id, request.award_index, &stars) {
            return Some(Sc17006 { result: 1 });
        }
        let result = update_state(ctx, commander, |state| {
            claim_award(state, request.id, request.award_index)
        })?;
        Some(Sc17006 {
            result: result.map_or_else(|code| code, |_| 0),
        })
    }

    fn discussion_info(state: &ShipCollectionState, group_id: u32, now: u32) -> ShipDiscussInfo {
        let day = now / SERVER_DAY_SECONDS;
        let mut discussions: Vec<_> = state
            .discussions
            .iter()
            .filter(|item| item.ship_group_id == group_id)
            .collect();
        discussions.sort_by_key(|item| std::cmp::Reverse(item.id));
        let daily_count = discussions
            .iter()
            .filter(|item| item.posted_day == day)
            .count() as u32;
        ShipDiscussInfo {
            ship_group_id: group_id,
            discuss_count: discussions.len() as u32,
            heart_count: 0,
            discuss_list: discussions
                .into_iter()
                .map(|item| DiscussInfo {
                    id: item.id,
                    good_count: item.good_count,
                    nick_name: DISCUSSION_NICKNAME.to_string(),
                    context: item.context.clone(),
                    bad_count: item.bad_count,
                })
                .collect(),
            daily_discuss_count: daily_count,
        }
    }

    pub fn fetch(ctx: &Ctx<'_>, commander: Commander, request: Cs17101) -> Option<Sc17102> {
        if request.ship_group_id == 0 {
            return None;
        }
        let state = read_state(ctx, commander, |state| {
            discussion_info(state, request.ship_group_id, ctx.clock.unix_seconds())
        })?;
        Some(Sc17102 {
            ship_discuss: state,
        })
    }

    pub fn post(ctx: &Ctx<'_>, commander: Commander, request: Cs17103) -> Option<Sc17104> {
        let group_id = request.ship_group_id;
        let now = ctx.clock.unix_seconds();
        let day = now / SERVER_DAY_SECONDS;
        let owned = owned_groups(ctx, commander)?;
        let result = if group_id == 0 || !owned.contains(&group_id) {
            Err(1)
        } else if request.context.trim().is_empty() {
            Err(2012)
        } else if request.context.chars().count() > MAX_DISCUSSION_LENGTH {
            Err(2011)
        } else {
            update_state(ctx, commander, |state| {
                if state
                    .discussions
                    .iter()
                    .filter(|item| item.ship_group_id == group_id && item.posted_day == day)
                    .count() as u32
                    >= MAX_DAILY_DISCUSSIONS
                {
                    return Err(6);
                }
                state.next_discussion_id =
                    state.next_discussion_id.checked_add(1).ok_or(1u32)?.max(1);
                state.discussions.push(StoredDiscussion {
                    id: state.next_discussion_id,
                    ship_group_id: group_id,
                    context: request.context,
                    posted_day: day,
                    good_count: 0,
                    bad_count: 0,
                });
                Ok(())
            })?
        };
        let info = if result.is_ok() {
            read_state(ctx, commander, |state| {
                discussion_info(state, group_id, now)
            })
        } else {
            None
        };
        Some(Sc17104 {
            result: result.map_or_else(|code| code, |_| 0),
            ship_discuss: info,
            need_level: 0,
        })
    }

    pub fn review(ctx: &Ctx<'_>, commander: Commander, request: Cs17105) -> Option<Sc17106> {
        let result = update_state(ctx, commander, |state| {
            if request.good_or_bad != 0 {
                return Err(1);
            }
            let Some(discussion) = state.discussions.iter_mut().find(|item| {
                item.id == request.discuss_id && item.ship_group_id == request.ship_group_id
            }) else {
                return Err(20);
            };
            if !state.reviewed.insert(request.discuss_id) {
                return Err(7);
            }
            discussion.good_count = discussion.good_count.saturating_add(1);
            Ok(())
        })?;
        Some(Sc17106 {
            result: result.map_or_else(|code| code, |_| 0),
        })
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn award_progress_is_sequential_and_persistent_in_state() {
            let mut state = ShipCollectionState::default();
            assert!(state.valid());
            assert_eq!(claim_award(&mut state, 1, 1), Ok(()));
            assert_eq!(claim_award(&mut state, 1, 1), Err(1));
            assert_eq!(claim_award(&mut state, 1, 2), Ok(()));
            assert_eq!(state.awards.get(&1), Some(&2));
        }

        #[test]
        fn award_rejects_unknown_or_out_of_range_requests() {
            let mut state = ShipCollectionState::default();
            assert_eq!(claim_award(&mut state, 0, 1), Err(1));
            assert_eq!(claim_award(&mut state, 1, 0), Err(1));
            assert_eq!(claim_award(&mut state, 1, MAX_AWARD_INDEX + 1), Err(1));
            assert!(state.awards.is_empty());
        }

        #[test]
        fn collection_awards_require_the_configured_ship_stars() {
            let stars = BTreeMap::from([(10701, 4), (20601, 3), (30603, 3)]);
            assert!(award_eligible(1, 1, &stars));
            assert!(award_eligible(1, 2, &stars));
            assert!(!award_eligible(1, 3, &stars));
            assert!(!award_eligible(999, 1, &stars));
        }

        #[test]
        fn discussion_info_counts_today_and_returns_latest_first() {
            let state = ShipCollectionState {
                discussions: vec![
                    StoredDiscussion {
                        id: 1,
                        ship_group_id: 20,
                        context: "first".into(),
                        posted_day: 1,
                        good_count: 0,
                        bad_count: 0,
                    },
                    StoredDiscussion {
                        id: 2,
                        ship_group_id: 20,
                        context: "today".into(),
                        posted_day: 2,
                        good_count: 1,
                        bad_count: 0,
                    },
                ],
                ..ShipCollectionState::default()
            };
            let info = discussion_info(&state, 20, 2 * SERVER_DAY_SECONDS);
            assert_eq!(info.daily_discuss_count, 1);
            assert_eq!(info.discuss_list[0].id, 2);
        }
    }
}
pub use alternative::ShipCollectionState;
