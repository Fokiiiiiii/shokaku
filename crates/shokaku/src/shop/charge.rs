use crate::{
    inventory::ledger::{Drop as InventoryDrop, DropKind, Inventory},
    network::router::{Commander, Ctx, Push, Reply},
    packet::Packet,
    proto::*,
};
use prost::Message;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

const PAYMENT_DISABLED: u32 = 5002;
const FREE_RECEIVED: u32 = 9999;
const PURCHASE_LIMIT: u32 = 6;
const DAY: u32 = 86_400;
const MONTH: u32 = 30 * DAY;
const MING_SHI_EXP_PER_TAP: u32 = 5;
const MING_SHI_DAILY_TAPS: u32 = 2;
const EXCHANGE_CODE: &str = "SHOKAKU";
const EXCHANGE_REWARD_RESOURCE: u32 = 1;
const EXCHANGE_REWARD_COUNT: u64 = 1000;
const RESULT_FAILED: u32 = 1;
const RESULT_CODE_REDEEMED: u32 = 7;
const RESULT_CODE_UNKNOWN: u32 = 20;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChargeState {
    #[serde(default)]
    pub ming_shi_exp_added: u32,
    #[serde(default)]
    pub ming_shi_taps: u32,
    #[serde(default)]
    pub ming_shi_day: i64,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub redeemed_codes: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub purchases: BTreeMap<u32, u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub daily_purchases: BTreeMap<u32, u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub daily_purchase_day: Option<i64>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub doubled: BTreeSet<u32>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub month_left_date: u32,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub month_next_reward: u32,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub combat_ui: BTreeSet<u32>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub icon_frames: BTreeSet<u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub passes: BTreeMap<u32, Vec<u8>>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub cg_skins: BTreeSet<u32>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub cg_character: u32,
}

fn is_zero(value: &u32) -> bool {
    *value == 0
}

impl ChargeState {
    pub fn valid(&self) -> bool {
        self.ming_shi_taps <= MING_SHI_DAILY_TAPS
            && self.ming_shi_exp_added <= 1_000_000
            && self.redeemed_codes.len() <= 256
            && self.cg_skins.len() <= 256
            && !self.cg_skins.contains(&0)
            && (self.cg_character == 0 || self.cg_skins.contains(&self.cg_character))
            && self
                .passes
                .values()
                .all(|data| Activityinfo::decode(data.as_slice()).is_ok())
            && self
                .redeemed_codes
                .iter()
                .all(|code| !code.is_empty() && code.len() <= 64)
    }
}

pub struct Charge;
pub struct Confirm;
pub struct ClickMingShi;
pub struct ExchangeCode;
pub struct ChargeFailed;
pub struct RefundCharge;

impl Packet for Charge {
    const REQUEST: u16 = 11501;
    const RESPONSE: u16 = 11502;
    type Request = Cs11501;
    type Response = Sc11502;
    fn failure_response() -> Option<Self::Response> {
        Some(Sc11502 {
            result: PAYMENT_DISABLED,
            ..Default::default()
        })
    }
}

impl Packet for Confirm {
    const REQUEST: u16 = 11504;
    const RESPONSE: u16 = 11505;
    type Request = Cs11504;
    type Response = Sc11505;
}

impl Packet for ClickMingShi {
    const REQUEST: u16 = 11506;
    const RESPONSE: u16 = 11507;
    type Request = Cs11506;
    type Response = Sc11507;
}

impl Packet for ExchangeCode {
    const REQUEST: u16 = 11508;
    const RESPONSE: u16 = 11509;
    type Request = Cs11508;
    type Response = Sc11509;
}

impl Packet for ChargeFailed {
    const REQUEST: u16 = 11510;
    const RESPONSE: u16 = 0;
    type Request = Cs11510;
    type Response = Sc11509;
}

impl Packet for RefundCharge {
    const REQUEST: u16 = 11513;
    const RESPONSE: u16 = 11514;
    type Request = Cs11513;
    type Response = Sc11514;
    fn failure_response() -> Option<Self::Response> {
        Some(Sc11514 {
            result: PAYMENT_DISABLED,
            ..Default::default()
        })
    }
}

pub fn charge(ctx: &Ctx<'_>, commander: Commander, req: Cs11501) -> Option<Reply<Sc11502>> {
    let (result, pushes) = free_charge(ctx, commander, req.shop_id, req.device, false);
    Some(Reply {
        response: Sc11502 {
            result,
            pay_id: String::new(),
            url: String::new(),
            order_sign: String::new(),
        },
        pushes,
    })
}

pub(crate) fn free_charge_enabled() -> bool {
    std::env::var_os("SHOKAKU_FREE_CHARGE").as_deref() != Some(std::ffi::OsStr::new("0"))
}

#[derive(Clone, PartialEq, Message)]
struct ChargeNotice {
    #[prost(uint32, required, tag = "1")]
    shop_id: u32,
    #[prost(string, required, tag = "2")]
    pay_id: String,
    #[prost(uint32, required, tag = "3")]
    gem: u32,
    #[prost(uint32, required, tag = "4")]
    gem_free: u32,
}

fn numeric(row: &Value, key: &str) -> u32 {
    row[key]
        .as_u64()
        .and_then(|n| n.try_into().ok())
        .unwrap_or_default()
}

fn in_time(row: &Value, region: &str, now: u32) -> bool {
    let time = &row["time"];
    if time.as_str() == Some("always") {
        return true;
    }
    let timestamp = |i: usize| crate::activity::permanent::timer_timestamp(time.get(i)?, region);
    matches!((timestamp(0), timestamp(1)), (Some(start), Some(end)) if (start..=end).contains(&now))
}

fn triples(value: &Value) -> Vec<[u32; 3]> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|row| serde_json::from_value(row.clone()).ok())
        .collect()
}

fn pack_rewards(data: &crate::player::gamedata::GameData, row: &Value) -> Vec<[u32; 3]> {
    let drops = triples(&row["drop_item"]);
    if let [[2, id, 1]] = drops.as_slice()
        && let Some(item) = data.item(*id)
        && item.usage.as_deref() == Some("usage_drop")
        && let Some(display) = &item.display_icon
    {
        let contents = triples(display);
        if !contents.is_empty() {
            return contents;
        }
    }
    if drops.is_empty() {
        triples(&row["extra_service_item"])
    } else {
        drops
    }
}

fn lucky_skin(data: &crate::player::gamedata::GameData, relation: u32, seed: u32) -> Option<u32> {
    let table = data.world_config("item_virtual_data_statistics", relation)?;
    let entries: Vec<[u32; 2]> =
        serde_json::from_value(table["combination_display"].clone()).ok()?;
    let total: u32 = entries.iter().map(|entry| entry[1]).sum();
    let draw = seed
        .wrapping_mul(1_664_525)
        .wrapping_add(1_013_904_223)
        .checked_rem(total)?;
    let mut cumulative = 0;
    entries.into_iter().find_map(|[id, weight]| {
        cumulative += weight;
        (draw < cumulative).then_some(id)
    })
}

fn pass_rewards(
    data: &crate::player::gamedata::GameData,
    snapshot: &crate::login::snapshot::Snapshot,
    charge: &mut ChargeState,
    row: &Value,
    region: &str,
) -> Option<(Activityinfo, Vec<[u32; 3]>)> {
    let [activity, added] = serde_json::from_value::<[u32; 2]>(row["sub_display"].clone()).ok()?;
    for (points, awards) in [
        ("battlepass_event_pt", "battlepass_event_award"),
        (
            "black_friday_battlepass_event_pt",
            "black_friday_battlepass_event_award",
        ),
    ] {
        let Some(pass) = data.world_config(points, activity) else {
            continue;
        };
        let mut info = charge
            .passes
            .get(&activity)
            .and_then(|payload| Activityinfo::decode(payload.as_slice()).ok())
            .or_else(|| {
                Sc11200::decode(snapshot.payload(11200)?)
                    .ok()?
                    .activity_list
                    .into_iter()
                    .find(|row| row.id == activity)
            })
            .unwrap_or(Activityinfo {
                id: activity,
                stop_time: crate::activity::permanent::timer_timestamp(&row["time"][1], region)?,
                ..Default::default()
            });
        let limits: Vec<u32> = serde_json::from_value(pass["target"].clone()).ok()?;
        let ids: Vec<u32> = serde_json::from_value(pass["award_pay"].clone()).ok()?;
        let total = info
            .data1
            .unwrap_or_default()
            .saturating_add(added)
            .min(*limits.last()?);
        let mut rewards = Vec::new();
        for (limit, id) in limits.into_iter().zip(ids) {
            if limit <= total && !info.data2_list.contains(&limit) {
                let Some(award) = data.world_config(awards, id) else {
                    continue;
                };
                let drop: [u32; 3] = serde_json::from_value(award["drop_client"].clone()).ok()?;
                rewards.push(drop);
                info.data2_list.push(limit);
            }
        }
        info.data1 = Some(total);
        info.data2 = Some(1);
        charge.passes.insert(activity, info.encode_to_vec());
        return Some((info, rewards));
    }
    None
}

fn push<M: Message>(pushes: &mut Vec<Push>, packet_id: u16, message: &M) {
    pushes.push(Push {
        packet_id,
        payload: message.encode_to_vec(),
    });
}

fn month_rewards(row: &Value) -> Vec<Dropinfo> {
    triples(&row["drop_item"])
        .into_iter()
        .map(|[kind, id, number]| Dropinfo {
            r#type: kind,
            id,
            number,
        })
        .collect()
}

fn deliver_due(
    charge: &mut ChargeState,
    mailbox: &mut crate::mail::lists::Mailbox,
    row: &Value,
    now: u32,
) -> Result<Option<Sc30001>, u32> {
    let mut counters = None;
    while charge.month_next_reward != 0
        && charge.month_next_reward <= charge.month_left_date.min(now)
    {
        counters = Some(
            mailbox
                .send_rewards(
                    charge.month_next_reward,
                    row["name"].as_str().unwrap_or("翔鶴"),
                    month_rewards(row),
                )
                .ok_or(PAYMENT_DISABLED)?,
        );
        charge.month_next_reward = charge.month_next_reward.saturating_add(DAY);
    }
    Ok(counters)
}

pub fn deliver_month_rewards(ctx: &Ctx<'_>, commander: u32) -> Option<Sc30001> {
    if !free_charge_enabled() {
        return None;
    }
    let state = ctx.player_state?;
    let now = ctx.clock.unix_seconds();
    let row = ctx
        .gamedata?
        .charge_products
        .values()
        .find(|row| numeric(row, "extra_service") == 2)?;
    if !state.read(Some(commander), |doc| {
        doc.charge_state.as_ref().is_some_and(|charge| {
            charge.month_next_reward != 0
                && charge.month_next_reward <= charge.month_left_date.min(now)
        })
    })? {
        return None;
    }
    state
        .write(Some(commander), |doc| {
            deliver_due(
                doc.charge_state.as_mut().ok_or(PAYMENT_DISABLED)?,
                doc.mailbox.get_or_insert_with(Default::default),
                row,
                now,
            )
        })?
        .ok()
        .flatten()
}

pub(crate) fn project_profile(payload: &[u8], charge: &ChargeState, now: u32) -> Option<Vec<u8>> {
    let mut wire = crate::wire::WireMessage::parse(payload)?;
    if charge.month_left_date != 0 {
        wire.fields.retain(|field| {
            field.tag != 20
                || field
                    .value
                    .as_bytes()
                    .and_then(|bytes| Cardinfo::decode(bytes).ok())
                    .is_none_or(|card| card.r#type != 1)
        });
        if charge.month_left_date.saturating_add(DAY) > now {
            wire.fields.push(crate::wire::WireField {
                tag: 20,
                value: crate::wire::WireValue::LengthDelimited(
                    Cardinfo {
                        r#type: 1,
                        left_date: charge.month_left_date,
                    }
                    .encode_to_vec(),
                ),
            });
        }
    }
    let profile = Sc11003::decode(payload).ok()?;
    for id in charge
        .combat_ui
        .difference(&profile.battle_ui_list.into_iter().collect())
    {
        wire.fields.push(crate::wire::WireField {
            tag: 49,
            value: crate::wire::WireValue::Varint(u64::from(*id)),
        });
    }
    for id in charge
        .icon_frames
        .iter()
        .filter(|id| !profile.icon_frame_list.iter().any(|frame| frame.id == **id))
    {
        wire.fields.push(crate::wire::WireField {
            tag: 32,
            value: crate::wire::WireValue::LengthDelimited(
                Idtimeinfo { id: *id, time: 0 }.encode_to_vec(),
            ),
        });
    }
    if !charge.cg_skins.is_empty() {
        let existing = profile.illus.into_iter().next();
        let mut owned = existing
            .as_ref()
            .map(|illus| illus.illus_list.iter().copied().collect::<BTreeSet<_>>())
            .unwrap_or_default();
        owned.extend(charge.cg_skins.iter().copied());
        let id = if charge.cg_character != 0 {
            charge.cg_character
        } else {
            existing.map_or(0, |illus| illus.id)
        };
        wire.fields.retain(|field| field.tag != 56);
        wire.fields.push(crate::wire::WireField {
            tag: 56,
            value: crate::wire::WireValue::LengthDelimited(
                SkinIllus {
                    id,
                    illus_list: owned.into_iter().collect(),
                }
                .encode_to_vec(),
            ),
        });
    }
    Some(wire.encode())
}

pub struct ChangeCgPainting;
impl Packet for ChangeCgPainting {
    const REQUEST: u16 = 11036;
    const RESPONSE: u16 = 11037;
    type Request = Cs11036;
    type Response = Sc11037;
}

pub fn change_cg_painting(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: Cs11036,
) -> Option<Sc11037> {
    let result = match ctx.player_state.map(|state| {
        state.write(Some(commander.0), |doc| {
            let charge = doc.charge_state.get_or_insert_with(Default::default);
            if !charge.cg_skins.contains(&request.id) {
                return Err(RESULT_FAILED);
            }
            charge.cg_character = request.id;
            Ok(())
        })
    }) {
        Some(Some(Ok(()))) => 0,
        Some(Some(Err(crate::player::store::StoreError::Rejected(code)))) => code,
        _ => RESULT_FAILED,
    };
    Some(Sc11037 { result })
}

pub(crate) fn project_passes(payload: &[u8], charge: &ChargeState, now: u32) -> Option<Vec<u8>> {
    let mut all = Sc11200::decode(payload).ok()?;
    for (id, bytes) in &charge.passes {
        let saved = Activityinfo::decode(bytes.as_slice()).ok()?;
        if let Some(info) = all.activity_list.iter_mut().find(|info| info.id == *id) {
            info.data1 = info.data1.max(saved.data1);
            info.data2 = saved.data2;
            info.data2_list = saved.data2_list;
        } else if saved.stop_time > now {
            all.activity_list.push(saved);
        }
    }
    Some(all.encode_to_vec())
}

fn free_charge(
    ctx: &Ctx<'_>,
    commander: Commander,
    id: u32,
    device: u32,
    refund: bool,
) -> (u32, Vec<Push>) {
    let disabled = (PAYMENT_DISABLED, Vec::new());
    if !free_charge_enabled() || !matches!(device, 2 | 7 | 8 | 11 | 51) {
        return disabled;
    }
    let (Some(state), Some(snapshot), Some(data)) = (ctx.player_state, ctx.snapshot, ctx.gamedata)
    else {
        return disabled;
    };
    let Some(row) = data.charge_products.get(&id) else {
        return disabled;
    };
    let now = ctx.clock.unix_seconds();
    match state.write(Some(commander.0), |doc| {
        let resources = snapshot.payload(11003).ok_or(PAYMENT_DISABLED)?;
        let items = snapshot.payload(15001).ok_or(PAYMENT_DISABLED)?;
        let profile = Sc11003::decode(resources).map_err(|_| PAYMENT_DISABLED)?;
        let level = doc
            .gm
            .as_ref()
            .and_then(|gm| gm.commander_level)
            .unwrap_or(profile.level);
        if !in_time(row, &doc.region, now)
            || row["limit_args"]
                .as_array()
                .into_iter()
                .flatten()
                .any(|arg| {
                    arg[0].as_str() == Some("level")
                        && u64::from(level) < arg[1].as_u64().unwrap_or(0)
                })
        {
            return Err(PURCHASE_LIMIT);
        }
        let mut charge = doc.charge_state.clone().unwrap_or_default();
        let service = numeric(row, "extra_service");
        let limit_type = numeric(row, "limit_type");
        let limit = numeric(row, "limit_arg");
        let counts = if limit_type == 4 {
            let day = server_day(&doc.region, now);
            if charge.daily_purchase_day != Some(day) {
                charge.daily_purchase_day = Some(day);
                charge.daily_purchases.clear();
            }
            &charge.daily_purchases
        } else {
            &charge.purchases
        };
        let count = counts.get(&id).copied().unwrap_or(0);
        let group = numeric(row, "limit_group");
        let group_blocked = group != 0
            && data.charge_products.iter().any(|(other_id, other)| {
                numeric(other, "limit_group") == group
                    && numeric(other, "limit_arg") < limit
                    && !charge.purchases.contains_key(other_id)
            });
        let month = service == 2;
        if (matches!(limit_type, 2 | 4 | 99) && limit != 0 && count >= limit)
            || (matches!(limit_type, 3 | 5) && (count > 0 || group_blocked))
        {
            return Err(PURCHASE_LIMIT);
        }
        let gem = numeric(row, "gem");
        let gem_free = if numeric(row, "first_pay_double") != 0 && charge.doubled.insert(id) {
            gem
        } else {
            numeric(row, "extra_gem")
        };
        let skin_relation = numeric(row, "skin_inquire_relation");
        let mut rewards = if month {
            Vec::new()
        } else if skin_relation != 0 {
            triples(&row["extra_service_item"])
        } else {
            pack_rewards(data, row)
        };
        if skin_relation != 0 {
            let skin = lucky_skin(data, skin_relation, now ^ id ^ commander.0 ^ count)
                .ok_or(PAYMENT_DISABLED)?;
            let owned = crate::login::roster::Roster::new(snapshot, ctx.grant, doc)
                .owned_skin_ids(now)
                .ok_or(PAYMENT_DISABLED)?;
            let entry = rewards
                .iter_mut()
                .find(|reward| reward[0] == 2 && reward[1] == skin_relation)
                .ok_or(PAYMENT_DISABLED)?;
            *entry = if owned.contains(&skin) {
                let price = data
                    .shop_templates()
                    .find_map(|(_, row)| {
                        (row["genre"].as_str() == Some("skin_shop")
                            && row["effect_args"][0].as_u64() == Some(u64::from(skin)))
                        .then(|| numeric(row, "resource_num"))
                    })
                    .ok_or(PAYMENT_DISABLED)?;
                [1, 14, price]
            } else {
                [7, skin, 1]
            };
        }
        let mut skin_ids = Vec::new();
        let mut mail_rewards = Vec::new();
        let mut drops = Vec::new();
        let mut pushes = Vec::new();
        let mut styles_changed = false;
        let mut equipment_skins_changed = false;
        if month {
            let offset = day_offset(&doc.region);
            let midnight =
                now.saturating_sub((i64::from(now) - offset).rem_euclid(i64::from(DAY)) as u32);
            let previous = charge.month_left_date.max(
                profile
                    .card_list
                    .iter()
                    .find(|card| card.r#type == 1)
                    .map_or(0, |card| card.left_date),
            );
            if previous != 0
                && previous.saturating_add(DAY) > now.saturating_add(limit.saturating_mul(DAY))
            {
                return Err(PURCHASE_LIMIT);
            }
            let mailbox = doc.mailbox.get_or_insert_with(Default::default);
            let pending = deliver_due(&mut charge, mailbox, row, now)?;
            let start = if previous == 0 {
                midnight
            } else {
                previous.saturating_add(DAY).max(midnight)
            };
            if charge.month_next_reward == 0 || charge.month_next_reward < midnight {
                charge.month_next_reward = start;
            }
            charge.month_left_date = start.saturating_add(MONTH - DAY);
            if let Some(counters) = deliver_due(&mut charge, mailbox, row, now)?.or(pending) {
                push(&mut pushes, 30001, &counters);
            }
        }
        if service == 4 {
            let (activity, paid_rewards) =
                pass_rewards(data, snapshot, &mut charge, row, &doc.region)
                    .ok_or(PAYMENT_DISABLED)?;
            rewards = paid_rewards;
            push(
                &mut pushes,
                11201,
                &Sc11201 {
                    activity_info: activity,
                },
            );
        }
        for [kind, reward, number] in rewards {
            match kind {
                1 | 2 if skin_relation == 0 => drops.push(InventoryDrop {
                    kind: DropKind::from_lua(kind),
                    id: reward,
                    count: u64::from(number),
                }),
                7 => skin_ids.push(reward),
                4 => {
                    let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
                    let group = data.ship_template(reward).map(|ship| ship.group_type);
                    if group.is_some()
                        && !roster
                            .owned_ship_templates()
                            .into_iter()
                            .any(|id| data.ship_template(id).map(|ship| ship.group_type) == group)
                    {
                        pushes.extend(
                            crate::gm::command::grant_ships(ctx, doc, Some(reward), false)
                                .map_err(|_| PAYMENT_DISABLED)?
                                .pushes,
                        );
                    }
                }
                9 => {
                    crate::ship::dockyard::adjust_equip_skin(doc, reward, i64::from(number))
                        .ok_or(PAYMENT_DISABLED)?;
                    equipment_skins_changed = true;
                }
                14 => styles_changed |= charge.icon_frames.insert(reward),
                31 => styles_changed |= charge.combat_ui.insert(reward),
                34 if reward != 0 => styles_changed |= charge.cg_skins.insert(reward),
                1 | 2 => mail_rewards.push(Dropinfo {
                    r#type: kind,
                    id: reward,
                    number,
                }),
                8 if service == 4 => {
                    let id = data
                        .world_config("item_virtual_data_statistics", reward)
                        .filter(|row| numeric(row, "virtual_type") == 13)
                        .map(|row| numeric(row, "link_id"))
                        .filter(|id| data.item(*id).is_some())
                        .ok_or(PAYMENT_DISABLED)?;
                    drops.push(InventoryDrop {
                        kind: DropKind::Item,
                        id,
                        count: u64::from(number),
                    });
                }
                _ => return Err(PAYMENT_DISABLED),
            }
        }
        for (resource, amount) in [(4, gem), (14, gem_free)] {
            if amount > 0 {
                drops.push(InventoryDrop {
                    kind: DropKind::Resource,
                    id: resource,
                    count: u64::from(amount),
                });
            }
        }
        let inventory = Inventory::starting(snapshot).ok_or(PAYMENT_DISABLED)?;
        let ledger = inventory
            .grant(&doc.inventory.clone().unwrap_or_default(), &drops)
            .map_err(|_| PAYMENT_DISABLED)?;
        let effective = inventory.effective(&ledger);
        if drops.iter().any(|drop| drop.kind == DropKind::Item) {
            let bag = crate::inventory::ledger::project_items(items, &effective)
                .ok_or(PAYMENT_DISABLED)?;
            pushes.push(Push {
                packet_id: 15001,
                payload: bag,
            });
        }
        if !mail_rewards.is_empty() {
            let counters = doc
                .mailbox
                .get_or_insert_with(Default::default)
                .send_rewards(now, row["name"].as_str().unwrap_or("翔鶴"), mail_rewards)
                .ok_or(PAYMENT_DISABLED)?;
            push(&mut pushes, 30001, &counters);
        }
        if !skin_ids.is_empty() {
            let gm = doc.gm.get_or_insert_with(Default::default);
            gm.skins.extend(skin_ids.iter().copied());
            if service != 6 {
                let mut skin_list =
                    Sc12201::decode(snapshot.payload(12201).ok_or(PAYMENT_DISABLED)?)
                        .map_err(|_| PAYMENT_DISABLED)?;
                skin_list.skin_list = skin_ids
                    .into_iter()
                    .map(|id| Idtimeinfo { id, time: 0 })
                    .collect();
                push(&mut pushes, 12201, &skin_list);
            }
        }
        if equipment_skins_changed {
            let payload = crate::inventory::equipment_skins::login(
                doc,
                snapshot.payload(14101).ok_or(PAYMENT_DISABLED)?,
            )
            .ok_or(PAYMENT_DISABLED)?;
            pushes.push(Push {
                packet_id: 14101,
                payload,
            });
        }
        if limit_type == 4 {
            charge.daily_purchases.insert(id, count.saturating_add(1));
        } else {
            charge.purchases.insert(id, count.saturating_add(1));
        }
        doc.inventory = Some(ledger);
        doc.charge_state = Some(charge);
        push(
            &mut pushes,
            11503,
            &ChargeNotice {
                shop_id: id,
                pay_id: String::new(),
                gem,
                gem_free,
            },
        );
        if drops.iter().any(|drop| drop.kind == DropKind::Resource) {
            let resource_list = Sc11003::decode(
                crate::inventory::ledger::project_resources(resources, &effective)
                    .ok_or(PAYMENT_DISABLED)?
                    .as_slice(),
            )
            .map_err(|_| PAYMENT_DISABLED)?
            .resource_list;
            push(&mut pushes, 11004, &Sc11004 { resource_list });
        }
        if styles_changed || month {
            let mut payload = crate::inventory::ledger::project_resources(resources, &effective)
                .ok_or(PAYMENT_DISABLED)?;
            if let Some(level) = doc.gm.as_ref().and_then(|gm| gm.commander_level) {
                payload =
                    crate::gm::command::project_level(&payload, level).ok_or(PAYMENT_DISABLED)?;
            }
            if let Some(attire) = &doc.attire {
                payload = crate::player::attire_packets::project(&payload, attire)
                    .ok_or(PAYMENT_DISABLED)?;
            }
            let payload = project_profile(
                &payload,
                doc.charge_state.as_ref().ok_or(PAYMENT_DISABLED)?,
                now,
            )
            .ok_or(PAYMENT_DISABLED)?;
            pushes.push(Push {
                packet_id: 11003,
                payload,
            });
        }
        if pushes
            .iter()
            .any(|push| crate::protocol::encode_frame(push.packet_id, 0, &push.payload).is_none())
        {
            return Err(PAYMENT_DISABLED);
        }
        Ok(pushes)
    }) {
        Some(Ok(pushes)) => (
            if refund {
                PURCHASE_LIMIT
            } else {
                FREE_RECEIVED
            },
            pushes,
        ),
        Some(Err(crate::player::store::StoreError::Rejected(code))) => (code, Vec::new()),
        _ => disabled,
    }
}

pub fn confirm(_: &Ctx<'_>, _: Commander, _: Cs11504) -> Option<Sc11505> {
    Some(Sc11505 {
        result: RESULT_FAILED,
        shop_id: 0,
        gem: 0,
        gem_free: 0,
    })
}

pub(crate) fn server_day(region: &str, now: u32) -> i64 {
    (i64::from(now) - day_offset(region)).div_euclid(86_400)
}

pub(super) fn day_offset(region: &str) -> i64 {
    match crate::login::Region::parse(region) {
        Some(crate::login::Region::Jp | crate::login::Region::Kr) => 1_606_057_200i64,
        Some(crate::login::Region::Cn | crate::login::Region::Tw) => 1_606_060_800i64,
        Some(crate::login::Region::En) => 1_606_114_800i64,
        None => 0,
    }
}

pub fn click_ming_shi(ctx: &Ctx<'_>, commander: Commander, request: Cs11506) -> Option<Sc11507> {
    if request.state != 0 {
        return Some(Sc11507 {
            result: RESULT_FAILED,
        });
    }
    let Some(state) = ctx.player_state else {
        return Some(Sc11507 {
            result: RESULT_FAILED,
        });
    };
    let now = ctx.clock.unix_seconds();
    let day = state.read(Some(commander.0), |doc| server_day(&doc.region, now))?;
    let result = state.write(Some(commander.0), |doc| {
        let charge = doc.charge_state.get_or_insert_with(ChargeState::default);
        if charge.ming_shi_day != day {
            charge.ming_shi_day = day;
            charge.ming_shi_taps = 0;
        }
        if charge.ming_shi_taps >= MING_SHI_DAILY_TAPS {
            return Ok::<_, ()>(false);
        }
        charge.ming_shi_taps += 1;
        charge.ming_shi_exp_added = charge
            .ming_shi_exp_added
            .saturating_add(MING_SHI_EXP_PER_TAP);
        Ok::<_, ()>(true)
    })?;
    Some(Sc11507 {
        result: if matches!(result, Ok(true)) {
            0
        } else {
            RESULT_FAILED
        },
    })
}

pub fn exchange_code(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: Cs11508,
) -> Option<Reply<Sc11509>> {
    let Some(state) = ctx.player_state else {
        return Some(Reply::from(Sc11509 {
            result: RESULT_CODE_UNKNOWN,
        }));
    };
    let code = request.key.trim().to_ascii_uppercase();
    let result = state.write(Some(commander.0), |doc| {
        if code != EXCHANGE_CODE {
            return Ok::<_, u32>((RESULT_CODE_UNKNOWN, None));
        }
        let charge = doc.charge_state.get_or_insert_with(ChargeState::default);
        if charge.redeemed_codes.contains(&code) {
            return Ok::<_, u32>((RESULT_CODE_REDEEMED, None));
        }
        let snapshot = ctx.snapshot.ok_or(RESULT_FAILED)?;
        let inventory = Inventory::starting(snapshot).ok_or(RESULT_FAILED)?;
        let next = inventory
            .grant(
                &doc.inventory.clone().unwrap_or_default(),
                &[InventoryDrop {
                    kind: DropKind::Resource,
                    id: EXCHANGE_REWARD_RESOURCE,
                    count: EXCHANGE_REWARD_COUNT,
                }],
            )
            .map_err(|_| RESULT_FAILED)?;
        let effective = inventory.effective(&next);
        let resources = snapshot.payload(11003).ok_or(RESULT_FAILED)?;
        let projected = crate::inventory::ledger::project_resources(resources, &effective)
            .ok_or(RESULT_FAILED)?;
        let resource_list = Sc11003::decode(projected.as_slice())
            .map_err(|_| RESULT_FAILED)?
            .resource_list;
        charge.redeemed_codes.insert(code.clone());
        doc.inventory = Some(next);
        Ok::<_, u32>((0, Some(resource_list)))
    });
    let (result, resources) = result.and_then(Result::ok).unwrap_or((RESULT_FAILED, None));
    let reply = Reply::from(Sc11509 { result });
    Some(match resources {
        Some(resource_list) => reply.with_push(11004, &Sc11004 { resource_list }),
        None => reply,
    })
}

pub fn charge_failed(_: &Ctx<'_>, _: Commander, _: Option<Cs11510>) {}

pub fn refund_charge(ctx: &Ctx<'_>, commander: Commander, req: Cs11513) -> Option<Reply<Sc11514>> {
    let (result, pushes) = free_charge(ctx, commander, req.shop_id, req.device, true);
    Some(Reply {
        response: Sc11514 {
            result,
            pay_id: String::new(),
            url: String::new(),
            order_sign: String::new(),
        },
        pushes,
    })
}

pub fn router(router: crate::network::router::Router) -> crate::network::router::Router {
    router
        .authed_with_pushes::<Charge, _>(charge)
        .authed::<Confirm, _>(confirm)
        .authed::<ClickMingShi, _>(click_ming_shi)
        .authed_with_pushes::<ExchangeCode, _>(exchange_code)
        .authed_silent::<ChargeFailed, _>(charge_failed)
        .authed_with_pushes::<RefundCharge, _>(refund_charge)
        .authed::<ChangeCgPainting, _>(change_cg_painting)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        login::Region,
        network::router::FixedClock,
        player::{commander_lookup::AuthenticatedProfile, state::PlayerState},
    };
    use std::{
        fs,
        path::PathBuf,
        sync::atomic::{AtomicUsize, Ordering},
    };

    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let path = std::env::temp_dir().join(format!(
                "charge-packets-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn player() -> (TempDir, PlayerState) {
        let temp = TempDir::new();
        let path = temp.0.join("state.json");
        fs::write(&path, r#"{"region":"JP","account_id":77,"commander_id":77,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined"}"#).unwrap();
        let profile = AuthenticatedProfile {
            account_id: 77,
            commander_id: 77,
            level: 1,
        };
        let state = PlayerState::load(&path, Region::Jp, profile, &Default::default()).unwrap();
        (temp, state)
    }

    #[test]
    fn cg_painting_needs_an_owned_cg_and_projects_into_the_profile() {
        let (_temp, player) = player();
        let ctx = Ctx {
            player_state: Some(&player),
            grant: None,
            snapshot: None,
            gamedata: None,
            clock: &FixedClock(1_700_000_000),
        };
        let change = |id| change_cg_painting(&ctx, Commander(77), Cs11036 { id }).unwrap();
        assert_ne!(change(1).result, 0);
        assert!(
            player
                .write(Some(77), |doc| {
                    doc.charge_state
                        .get_or_insert_with(Default::default)
                        .cg_skins
                        .insert(1);
                    Ok::<_, ()>(())
                })
                .unwrap()
                .is_ok()
        );
        assert_ne!(change(2).result, 0);
        assert_eq!(change(1).result, 0);
        let charge = player
            .read(Some(77), |doc| doc.charge_state.clone())
            .flatten()
            .unwrap();
        assert_eq!(charge.cg_character, 1);
        assert!(charge.valid());

        let base = Sc11003 {
            illus: vec![SkinIllus {
                id: 0,
                illus_list: vec![3],
            }],
            ..Default::default()
        }
        .encode_to_vec();
        let projected =
            Sc11003::decode(project_profile(&base, &charge, 0).unwrap().as_slice()).unwrap();
        assert_eq!(
            projected.illus,
            vec![SkinIllus {
                id: 1,
                illus_list: vec![1, 3],
            }]
        );

        let mut unowned = charge.clone();
        unowned.cg_character = 2;
        assert!(!unowned.valid());
    }

    #[test]
    fn charge_replay_grants_first_double_and_never_starts_payment() {
        let (Some(snapshot), Some(data)) = (
            std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE"),
            std::env::var_os("SHOKAKU_TEST_GAMEDATA"),
        ) else {
            return;
        };
        let snapshot =
            crate::login::snapshot::Snapshot::load(snapshot, Region::Jp, 190001).unwrap();
        let data = crate::player::gamedata::GameData::load(data).unwrap();
        let (_temp, player) = player();
        let ctx = Ctx {
            player_state: Some(&player),
            grant: None,
            snapshot: Some(&snapshot),
            gamedata: Some(&data),
            clock: &FixedClock(1_700_000_000),
        };
        let router = crate::network::routes::router();
        let mut session = crate::network::session::Session::new("127.0.0.1:1234".parse().unwrap());
        session.authenticated = Some(77);
        let frames = router
            .dispatch_all(
                &ctx,
                &session,
                &crate::protocol::Frame {
                    marker: 0,
                    packet_id: 11501,
                    packet_index: 19,
                    payload: Cs11501 {
                        shop_id: 3,
                        device: 11,
                    }
                    .encode_to_vec(),
                },
            )
            .unwrap();
        let response = Sc11502::decode(frames[0].payload.as_slice()).unwrap();
        assert_ne!(response.result, 0);
        assert!(
            response.pay_id.is_empty() && response.url.is_empty() && response.order_sign.is_empty()
        );
        assert_eq!(frames[0].packet_index, 19);
        if !free_charge_enabled() {
            assert_eq!(response.result, PAYMENT_DISABLED);
            assert_eq!(frames.len(), 1);
            assert!(
                player
                    .read(Some(77), |doc| doc.inventory.is_none())
                    .unwrap()
            );
            return;
        }
        assert!(frames.iter().any(|frame| frame.packet_id == 11503));
        let ledger = player
            .read(Some(77), |doc| doc.inventory.clone())
            .flatten()
            .unwrap();
        assert_eq!(
            ledger
                .deltas
                .iter()
                .filter(|drop| [4, 14].contains(&drop.id))
                .map(|drop| drop.amount)
                .sum::<i64>(),
            160
        );
        let no_state = Ctx {
            player_state: None,
            ..ctx
        };
        let (_sweep_dir, sweep_player) = self::player();
        let anonymous = crate::network::session::Session::new(session.peer);
        for id in data.charge_products.keys().copied().chain([0, u32::MAX]) {
            for (request, response) in [(11501, 11502), (11513, 11514)] {
                let packet = crate::protocol::Frame {
                    marker: 0,
                    packet_id: request,
                    packet_index: 20,
                    payload: Cs11501 {
                        shop_id: id,
                        device: 11,
                    }
                    .encode_to_vec(),
                };
                for (ctx, session) in [(&no_state, &session), (&ctx, &anonymous)] {
                    let frames = router.dispatch_all(ctx, session, &packet).unwrap();
                    assert_eq!(frames.len(), 1);
                    assert_eq!(frames[0].packet_id, response);
                    assert_no_payment(&frames[0]);
                }
                let now = data
                    .charge_products
                    .get(&id)
                    .and_then(|row| {
                        crate::activity::permanent::timer_timestamp(&row["time"][0], "JP")
                    })
                    .unwrap_or(1_798_000_000);
                let active = Ctx {
                    player_state: Some(&sweep_player),
                    clock: &FixedClock(now),
                    ..ctx
                };
                let frames = router.dispatch_all(&active, &session, &packet).unwrap();
                assert_eq!(frames[0].packet_id, response);
                assert_no_payment(&frames[0]);
            }
        }
        for (request, response) in [(11501, 11502), (11513, 11514)] {
            for payload in [
                vec![],
                vec![8],
                vec![8, 3],
                vec![10, 1, 3, 16, 1],
                Cs11501 {
                    shop_id: 3,
                    device: u32::MAX,
                }
                .encode_to_vec(),
            ] {
                let frames = router
                    .dispatch_all(
                        &ctx,
                        &session,
                        &crate::protocol::Frame {
                            marker: 0,
                            packet_id: request,
                            packet_index: 21,
                            payload,
                        },
                    )
                    .unwrap();
                assert_eq!(frames.len(), 1);
                assert_eq!(frames[0].packet_id, response);
                assert_no_payment(&frames[0]);
            }
        }
        let repeat = refund_charge(
            &ctx,
            Commander(77),
            Cs11513 {
                shop_id: 3,
                device: 11,
            },
        )
        .unwrap();
        assert_eq!(repeat.response.result, PURCHASE_LIMIT);
        let notice = repeat
            .pushes
            .iter()
            .find(|push| push.packet_id == 11503)
            .unwrap();
        assert_eq!(
            ChargeNotice::decode(notice.payload.as_slice())
                .unwrap()
                .gem_free,
            0
        );
        let packs = |ctx: &Ctx<'_>| {
            charge(
                ctx,
                Commander(77),
                Cs11501 {
                    shop_id: 2,
                    device: 11,
                },
            )
            .unwrap()
        };
        assert_eq!(packs(&ctx).response.result, FREE_RECEIVED);
        assert_eq!(packs(&ctx).response.result, PURCHASE_LIMIT);
        let daily = |ctx: &Ctx<'_>| {
            charge(
                ctx,
                Commander(77),
                Cs11501 {
                    shop_id: 2025,
                    device: 11,
                },
            )
            .unwrap()
            .response
            .result
        };
        assert_eq!(daily(&ctx), FREE_RECEIVED);
        assert_eq!(daily(&ctx), PURCHASE_LIMIT);
        assert_eq!(
            charge(
                &ctx,
                Commander(77),
                Cs11501 {
                    shop_id: 1,
                    device: 11
                }
            )
            .unwrap()
            .response
            .result,
            FREE_RECEIVED
        );
        let day_later = Ctx {
            clock: &FixedClock(1_700_000_000 + DAY),
            ..ctx
        };
        assert!(deliver_month_rewards(&day_later, 77).is_some());
        assert!(deliver_month_rewards(&day_later, 77).is_none());
        assert_eq!(daily(&day_later), FREE_RECEIVED);
        let season = &data.charge_products[&1030];
        let season_time =
            crate::activity::permanent::timer_timestamp(&season["time"][0], "JP").unwrap();
        let in_season = Ctx {
            clock: &FixedClock(season_time),
            ..ctx
        };
        let pass = charge(
            &in_season,
            Commander(77),
            Cs11501 {
                shop_id: 1030,
                device: 11,
            },
        )
        .unwrap();
        assert_eq!(pass.response.result, FREE_RECEIVED);
        let activity = pass
            .pushes
            .iter()
            .find(|frame| frame.packet_id == 11201)
            .unwrap();
        let activity = Sc11201::decode(activity.payload.as_slice())
            .unwrap()
            .activity_info;
        assert_eq!((activity.id, activity.data2), (7031, Some(1)));
        assert!(activity.data1.unwrap() >= 1500 && activity.data2_list.contains(&1500));
        let lucky = &data.charge_products[&9023];
        let lucky_time =
            crate::activity::permanent::timer_timestamp(&lucky["time"][0], "JP").unwrap();
        let lucky_ctx = Ctx {
            clock: &FixedClock(lucky_time),
            ..ctx
        };
        let lucky = charge(
            &lucky_ctx,
            Commander(77),
            Cs11501 {
                shop_id: 9023,
                device: 11,
            },
        )
        .unwrap();
        assert_eq!(lucky.response.result, FREE_RECEIVED);
        assert!(lucky.pushes.iter().any(|push| push.packet_id == 30001));
        assert!(
            player
                .read(Some(77), |doc| {
                    doc.mailbox.as_ref().unwrap().inbox.values().any(|mail| {
                        MailInfo::decode(mail.as_slice())
                            .unwrap()
                            .attachment_list
                            .iter()
                            .any(|drop| (drop.r#type, drop.id, drop.number) == (1, 14, 2026))
                    })
                })
                .unwrap()
        );
        let list = crate::shop::charge_list::route(
            &ctx,
            Commander(77),
            crate::shop::charge_list::ChargeListRequest { r#type: Some(0) },
        )
        .unwrap();
        assert_eq!(list.first_pay_list, vec![3]);
        assert!(
            list.pay_list
                .iter()
                .any(|entry| entry.shop_id == Some(3) && entry.pay_count == Some(2))
        );
        let saved: serde_json::Value = serde_json::Value::Object(
            crate::player::database::inspect(&_temp.0.join("state.json"))
                .unwrap()
                .unwrap(),
        );
        assert_eq!(saved["charge_state"]["purchases"]["2"], 1);
    }

    fn assert_no_payment(frame: &crate::protocol::Frame) {
        assert!(crate::wire::has_fields(&frame.payload, &[1, 2, 3, 4]));
        let response = Sc11502::decode(frame.payload.as_slice()).unwrap();
        assert_ne!(response.result, 0);
        assert!(
            response.pay_id.is_empty() && response.url.is_empty() && response.order_sign.is_empty()
        );
    }

    #[test]
    fn ming_shi_taps_are_saved_and_reset_at_server_midnight() {
        let (_temp, player) = player();
        let request = Cs11506 { state: 0 };
        let first_clock = FixedClock(1_606_057_200 + 100);
        let first_ctx = Ctx {
            player_state: Some(&player),
            grant: None,
            snapshot: None,
            gamedata: None,
            clock: &first_clock,
        };
        assert_eq!(
            click_ming_shi(&first_ctx, Commander(77), request.clone())
                .unwrap()
                .result,
            0
        );
        assert_eq!(
            click_ming_shi(&first_ctx, Commander(77), request.clone())
                .unwrap()
                .result,
            0
        );
        assert_eq!(
            click_ming_shi(&first_ctx, Commander(77), request.clone())
                .unwrap()
                .result,
            1
        );
        let saved = player
            .read(Some(77), |doc| doc.charge_state.clone().unwrap())
            .unwrap();
        assert_eq!(saved.ming_shi_exp_added, 10);
        assert_eq!(saved.ming_shi_taps, 2);

        let next_day_clock = FixedClock(1_606_057_200 + 86_400);
        let next_day_ctx = Ctx {
            clock: &next_day_clock,
            ..first_ctx
        };
        assert_eq!(
            click_ming_shi(&next_day_ctx, Commander(77), request)
                .unwrap()
                .result,
            0
        );
        let saved = player
            .read(Some(77), |doc| doc.charge_state.clone().unwrap())
            .unwrap();
        assert_eq!(saved.ming_shi_exp_added, 15);
        assert_eq!(saved.ming_shi_taps, 1);
    }

    #[test]
    fn exchange_code_unknown_result_matches_client_gametip() {
        let (_temp, player) = player();
        let clock = FixedClock(1);
        let ctx = Ctx {
            player_state: Some(&player),
            grant: None,
            snapshot: None,
            gamedata: None,
            clock: &clock,
        };
        let response = exchange_code(
            &ctx,
            Commander(77),
            Cs11508 {
                key: "not-a-code".to_owned(),
                platform: String::new(),
            },
        )
        .unwrap();
        assert_eq!(response.response.result, RESULT_CODE_UNKNOWN);
    }
}
