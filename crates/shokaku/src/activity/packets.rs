use crate::{
    inventory::ledger::{Cost, Drop, DropKind, Inventory},
    login::roster::Roster,
    network::router::{Commander, Ctx, Reply},
    packet::Packet,
    player::document::PlayerDocument,
    proto::{self, Activityinfo, Shipinfo},
};
use prost::Message;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

const TYPE_SUMMARY: u64 = 38;
const TYPE_BOSS: u64 = 52;
const TYPE_NEW_SERVER_SHOP: u64 = 83;
const TYPE_BUILD_FREE: u64 = 85;
const TYPE_BLACK_FRIDAY_SHOP: u64 = 120;
const BOSS_HP_MAX: u32 = 10_000;
const SHOP_FAILURE: u32 = 1;

pub struct Summary;
impl Packet for Summary {
    const REQUEST: u16 = 26021;
    const RESPONSE: u16 = 26022;
    type Request = proto::Cs26021;
    type Response = proto::Sc26022;
}

pub struct BossPage;
impl Packet for BossPage {
    const REQUEST: u16 = 26031;
    const RESPONSE: u16 = 26032;
    type Request = proto::Cs26031;
    type Response = proto::Sc26032;
}

pub struct NewServerShop;
impl Packet for NewServerShop {
    const REQUEST: u16 = 26041;
    const RESPONSE: u16 = 26042;
    type Request = proto::Cs26041;
    type Response = proto::Sc26042;
}

pub struct NewServerShopBuy;
impl Packet for NewServerShopBuy {
    const REQUEST: u16 = 26043;
    const RESPONSE: u16 = 26044;
    type Request = proto::Cs26043;
    type Response = proto::Sc26044;
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShopState {
    #[serde(default)]
    bought: BTreeMap<u32, BTreeMap<u32, u32>>,
    #[serde(default)]
    selected: BTreeMap<u32, BTreeMap<u32, Vec<u32>>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    build_tickets: BTreeMap<u32, i64>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    virtual_items: BTreeMap<u32, u32>,
}

impl ShopState {
    pub(crate) fn project_tickets(&self, payload: &[u8]) -> Option<Vec<u8>> {
        if self.build_tickets.is_empty() && self.virtual_items.is_empty() {
            return Some(payload.to_vec());
        }
        let mut activities = proto::Sc11200::decode(payload).ok()?;
        for info in &mut activities.activity_list {
            let delta = self
                .build_tickets
                .get(&info.id)
                .copied()
                .unwrap_or_default()
                .checked_add(i64::from(
                    self.virtual_items
                        .get(&info.id)
                        .copied()
                        .unwrap_or_default(),
                ))?;
            if delta != 0 {
                let count = i64::from(info.data1.unwrap_or(0)).saturating_add(delta);
                info.data1 = Some(count.clamp(0, i64::from(u32::MAX)) as u32);
            }
        }
        Some(activities.encode_to_vec())
    }

    fn adjust_tickets(&mut self, info: &Activityinfo, delta: i64) -> Option<()> {
        let next = self
            .build_tickets
            .get(&info.id)
            .copied()
            .unwrap_or(0)
            .checked_add(delta)?;
        let effective = i64::from(info.data1.unwrap_or(0))
            .checked_add(next)?
            .checked_add(i64::from(
                self.virtual_items
                    .get(&info.id)
                    .copied()
                    .unwrap_or_default(),
            ))?;
        u32::try_from(effective).ok()?;
        if next == 0 {
            self.build_tickets.remove(&info.id);
        } else {
            self.build_tickets.insert(info.id, next);
        }
        Some(())
    }

    fn add_virtual_item(&mut self, info: &Activityinfo, count: u32) -> Option<()> {
        let next = self
            .virtual_items
            .get(&info.id)
            .copied()
            .unwrap_or_default()
            .checked_add(count)?;
        let effective = i64::from(info.data1.unwrap_or_default())
            .checked_add(
                self.build_tickets
                    .get(&info.id)
                    .copied()
                    .unwrap_or_default(),
            )?
            .checked_add(i64::from(next))?;
        u32::try_from(effective).ok()?;
        self.virtual_items.insert(info.id, next);
        Some(())
    }
}

pub(crate) fn grant_island_virtual_item(
    ctx: &Ctx<'_>,
    doc: &mut PlayerDocument,
    item_id: u32,
    count: u32,
) -> Option<()> {
    let data = ctx.gamedata?;
    let item = data.world_config("item_virtual_data_statistics", item_id)?;
    if val(item, "virtual_type") != 101 || count == 0 {
        return None;
    }
    let activity_id = val(item, "link_id");
    if let Some((_, info, _)) = activity(ctx, activity_id) {
        doc.activity_shop_purchases
            .get_or_insert_with(ShopState::default)
            .add_virtual_item(&info, count)?;
    }
    Some(())
}

pub(crate) fn build_ticket_activity(ctx: &Ctx<'_>, pool_id: u32) -> Option<Activityinfo> {
    let data = ctx.gamedata?;
    let activities = proto::Sc11200::decode(ctx.snapshot?.payload(11200)?).ok()?;
    activities.activity_list.into_iter().find(|info| {
        info.stop_time > ctx.clock.unix_seconds()
            && data
                .world_config("activity_template", info.id)
                .is_some_and(|template| {
                    template.get("type").and_then(Value::as_u64) == Some(TYPE_BUILD_FREE)
                        && goods_ids(template).contains(&pool_id)
                })
    })
}

pub(crate) fn spend_build_tickets(
    doc: &mut crate::player::document::PlayerDocument,
    info: &Activityinfo,
    count: u32,
) -> Option<()> {
    doc.activity_shop_purchases
        .get_or_insert_with(ShopState::default)
        .adjust_tickets(info, -i64::from(count))
}

fn activity<'a>(ctx: &'a Ctx<'a>, id: u32) -> Option<(u64, Activityinfo, &'a Value)> {
    let snapshot = ctx.snapshot?;
    let infos = proto::Sc11200::decode(snapshot.payload(11200)?).ok()?;
    let info = infos.activity_list.iter().find(|info| info.id == id)?;
    if info.stop_time <= ctx.clock.unix_seconds() {
        return None;
    }
    let template = ctx.gamedata?.world_config("activity_template", id)?;
    let kind = template.get("type")?.as_u64()?;
    Some((kind, info.clone(), template))
}

fn empty_summary() -> proto::Sc26022 {
    proto::Sc26022 {
        result: 1,
        register_date: 0,
        guild_name: String::new(),
        chapter_id: 0,
        marry_number: 0,
        medal_number: 0,
        furniture_number: 0,
        furniture_worth: 0,
        character_id: 0,
        first_lady_id: 0,
        first_lady_name: String::new(),
        first_lady_time: 0,
        first_online: 0,
        world_max_task: 0,
        collect_num: 0,
        combat: 0,
        ship_num_total: 0,
        ship_num_120: 0,
        ship_num_125: 0,
        love200_num: 0,
        skin_num: 0,
        skin_ship_num: 0,
    }
}

fn secretary_template_id(ship_id: u32, ships: &[Shipinfo]) -> Option<u32> {
    ships
        .iter()
        .find(|ship| ship.id == ship_id)
        .map(|ship| ship.template_id)
}

fn summary_character_id(
    saved_secretary: Option<u32>,
    profile_secretary: Option<u32>,
    display_icon: u32,
    ships: &[Shipinfo],
    historical_templates: &[u32],
    default_template: Option<u32>,
) -> u32 {
    saved_secretary
        .and_then(|id| secretary_template_id(id, ships))
        .or_else(|| profile_secretary.and_then(|id| secretary_template_id(id, ships)))
        .or_else(|| {
            (display_icon != 0
                && (ships.iter().any(|ship| ship.template_id == display_icon)
                    || historical_templates.contains(&display_icon)))
            .then_some(display_icon)
        })
        .or_else(|| ships.first().map(|ship| ship.template_id))
        .or_else(|| historical_templates.first().copied())
        .or(default_template)
        .unwrap_or_default()
}

fn enrolled_summary_activity(
    ctx: &Ctx<'_>,
    doc: &crate::player::document::PlayerDocument,
    id: u32,
) -> bool {
    let Some(state) = doc.activity_permanent.as_ref() else {
        return false;
    };
    if !state.running.contains(&id)
        || !ctx.gamedata.is_some_and(|data| {
            data.world_config("activity_template", id)
                .and_then(|template| template.get("type"))
                .and_then(Value::as_u64)
                == Some(TYPE_SUMMARY)
        })
    {
        return false;
    }
    state
        .fleets
        .get(&id)
        .and_then(|bytes| Activityinfo::decode(bytes.as_slice()).ok())
        .is_some_and(|info| info.stop_time > ctx.clock.unix_seconds())
}

pub fn summary(ctx: &Ctx<'_>, commander: Commander, req: proto::Cs26021) -> Option<proto::Sc26022> {
    let (snapshot, state) = (ctx.snapshot?, ctx.player_state?);
    let document = state.read(Some(commander.0), Clone::clone)?;
    if activity(ctx, req.act_id).is_none_or(|(kind, _, _)| kind != TYPE_SUMMARY)
        && !enrolled_summary_activity(ctx, &document, req.act_id)
    {
        return Some(empty_summary());
    }
    let base = proto::Sc11003::decode(snapshot.payload(11003)?).ok()?;
    let ship_statistics = snapshot
        .payload(17001)
        .and_then(|payload| proto::Sc17001::decode(payload).ok());
    let mut dorm = crate::backyard::ops::read_snapshot(ctx, &document)?;
    if let Some(data) = ctx.gamedata {
        crate::backyard::ops::add_starter_furniture(&mut dorm, data);
    }
    let chapters = snapshot
        .payload(13001)
        .and_then(|payload| proto::Sc13001::decode(payload).ok())
        .map(|chapters| {
            chapters
                .chapter_list
                .iter()
                .filter(|chapter| chapter.pass_count > 0)
                .map(|chapter| chapter.id)
                .max()
                .unwrap_or_default()
        })
        .unwrap_or_default();
    let saved_chapter = document
        .chapter_progress
        .iter()
        .filter_map(|(&id, bytes)| {
            proto::Chapterinfo::decode(bytes.as_slice())
                .ok()
                .filter(|chapter| chapter.pass_count > 0)
                .map(|_| id)
        })
        .max()
        .unwrap_or_default();
    let roster = Roster::new(snapshot, ctx.grant, &document);
    let mut ships = Vec::new();
    for id in roster.owned_ids() {
        if let Some(ship) = roster.effective_ship(*id) {
            ships.push(ship);
        }
    }
    let married = ships.iter().filter(|ship| ship.propose != 0).count() as u32;
    let first = ships
        .iter()
        .filter(|ship| ship.propose != 0)
        .min_by_key(|ship| ship.propose);
    let furniture_worth = dorm
        .furniture_id_list
        .iter()
        .filter_map(|furniture| {
            let comfort = ctx
                .gamedata?
                .backyard_config("furniture_data_template", furniture.id)?
                .get("comfortable")?
                .as_u64()?;
            Some(comfort.saturating_mul(u64::from(furniture.count)))
        })
        .fold(0u64, u64::saturating_add)
        .min(u64::from(u32::MAX)) as u32;
    let mut collected_groups = ship_statistics
        .iter()
        .flat_map(|statistics| statistics.ship_info_list.iter().map(|ship| ship.id))
        .collect::<std::collections::BTreeSet<_>>();
    if let Some(collection) = &document.ship_collection {
        collected_groups.extend(collection.awards.keys().copied());
        collected_groups.extend(
            collection
                .discussions
                .iter()
                .map(|discussion| discussion.ship_group_id),
        );
    }
    let mut template_by_group = BTreeMap::new();
    if let Some(data) = ctx.gamedata {
        for template in data.ship_templates() {
            template_by_group
                .entry(template.group_type)
                .or_insert(template.id);
        }
        collected_groups.extend(ships.iter().filter_map(|ship| {
            data.ship_template(ship.template_id)
                .map(|template| template.group_type)
        }));
    }
    let collect_num = collected_groups.len().min(u32::MAX as usize) as u32;
    let historical_templates: Vec<u32> = collected_groups
        .iter()
        .filter_map(|group| template_by_group.get(group).copied())
        .collect();
    let default_template = ctx
        .gamedata
        .and_then(|data| data.ship_templates().next().map(|template| template.id));
    let guild_name = document
        .guild
        .as_ref()
        .map(|guild| guild.name.clone())
        .or_else(|| {
            document
                .guild_info
                .as_deref()
                .and_then(|bytes| proto::Sc60000::decode(bytes).ok())
                .map(|guild| guild.guild.base.name)
        })
        .unwrap_or_default();
    let world_max_task = document
        .world
        .as_ref()
        .into_iter()
        .flat_map(|world| &world.tasks)
        .filter(|task| task.submit_time != 0)
        .map(|task| task.id)
        .max()
        .unwrap_or_default();
    Some(proto::Sc26022 {
        result: 0,
        register_date: base.register_time,
        guild_name,
        chapter_id: chapters.max(saved_chapter),
        marry_number: married,
        medal_number: base.medal_id.len().min(u32::MAX as usize) as u32,
        furniture_number: dorm
            .furniture_id_list
            .iter()
            .fold(0u32, |total, furniture| {
                total.saturating_add(furniture.count)
            }),
        furniture_worth,
        character_id: summary_character_id(
            document
                .main_tutorial
                .as_ref()
                .and_then(|tutorial| tutorial.secretaries.first())
                .map(|secretary| secretary.ship_id),
            base.character.first().map(|secretary| secretary.key),
            base.display.as_ref().map_or(0, |display| display.icon),
            &ships,
            &historical_templates,
            default_template,
        ),
        first_lady_id: first.map_or(0, |ship| ship.template_id),
        first_lady_name: first.and_then(|ship| ship.name.clone()).unwrap_or_default(),
        first_lady_time: first.map_or(0, |ship| ship.propose),
        first_online: base.register_time,
        world_max_task,
        collect_num,
        combat: 0,
        ship_num_total: ships.len() as u32,
        ship_num_120: ships.iter().filter(|ship| ship.level >= 120).count() as u32,
        ship_num_125: ships.iter().filter(|ship| ship.level >= 125).count() as u32,
        love200_num: ships.iter().filter(|ship| ship.intimacy >= 20_000).count() as u32,
        skin_num: document.ship_skins.len() as u32,
        skin_ship_num: document.ship_skins.len() as u32,
    })
}

const BOSS_MILESTONES: [u32; 4] = [7500, 5000, 2500, 0];

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BossMarks {
    marks: BTreeMap<u32, BossMark>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct BossMark {
    boss_id: u32,
    times: [u32; 4],
}

impl BossMarks {
    pub fn valid(&self) -> bool {
        self.marks.len() <= 4096
            && self
                .marks
                .iter()
                .all(|(&id, mark)| id != 0 && mark.boss_id != 0)
    }

    fn update(&mut self, activity: u32, boss_id: u32, hp: u32, now: u32) -> (Vec<u32>, u32) {
        let mark = self.marks.entry(activity).or_insert(BossMark {
            boss_id,
            times: [0; 4],
        });
        if mark.boss_id != boss_id {
            *mark = BossMark {
                boss_id,
                times: [0; 4],
            };
        }
        for (index, threshold) in BOSS_MILESTONES.iter().enumerate() {
            if hp <= *threshold && mark.times[index] == 0 {
                mark.times[index] = now.max(1);
            }
        }
        (
            mark.times
                .iter()
                .copied()
                .take_while(|time| *time != 0)
                .collect(),
            mark.times[3],
        )
    }
}

fn boss_hp(hp: u32, damage: u64) -> u32 {
    if hp == 0 {
        return BOSS_HP_MAX;
    }
    ((u64::from(hp).saturating_sub(damage) * u64::from(BOSS_HP_MAX)) / u64::from(hp)) as u32
}

pub fn boss_page(
    ctx: &Ctx<'_>,
    commander: Commander,
    req: proto::Cs26031,
) -> Option<proto::Sc26032> {
    let failure = || proto::Sc26032 {
        result: 1,
        boss_hp: 0,
        milestones: Vec::new(),
        death: 0,
    };
    let Some((TYPE_BOSS, _, template)) = activity(ctx, req.act_id) else {
        return Some(failure());
    };
    let data = ctx.gamedata?;
    let Some(config_id) = template
        .get("config_id")
        .and_then(Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
    else {
        return Some(failure());
    };
    let boss_id = data
        .world_config("activity_event_worldboss", config_id)
        .and_then(|v| v.get("boss_id"))
        .and_then(Value::as_array)
        .and_then(|v| v.first())
        .and_then(Value::as_u64)
        .and_then(|v| u32::try_from(v).ok());
    let Some(boss_id) = boss_id else {
        return Some(failure());
    };
    let Some(hp) = data
        .world_config("extraenemy_template", boss_id)
        .and_then(|v| v.get("hp"))
        .and_then(Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
    else {
        return Some(failure());
    };
    let infos = proto::Sc11200::decode(ctx.snapshot?.payload(11200)?).ok()?;
    let damage: u64 = infos
        .activity_list
        .iter()
        .filter(|info| {
            let Some(t) = data.world_config("activity_template", info.id) else {
                return false;
            };
            if !matches!(t.get("type").and_then(Value::as_u64), Some(74 | 174)) {
                return false;
            }
            t.get("config_id")
                .and_then(Value::as_u64)
                .and_then(|v| u32::try_from(v).ok())
                .and_then(|id| data.world_config("activity_event_pt", id))
                .and_then(|v| v.get("link_id"))
                .and_then(Value::as_u64)
                == Some(u64::from(req.act_id))
        })
        .map(|info| u64::from(info.data1.unwrap_or(0)))
        .sum();
    let rate = boss_hp(hp, damage);
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        Ok::<_, ()>(
            doc.activity_boss_marks
                .get_or_insert_with(BossMarks::default)
                .update(req.act_id, boss_id, rate, ctx.clock.unix_seconds()),
        )
    })?;
    match result {
        Ok((milestones, death)) => Some(proto::Sc26032 {
            result: 0,
            boss_hp: rate,
            milestones,
            death,
        }),
        Err(_) => Some(failure()),
    }
}

fn shop_table(kind: u64) -> Option<&'static str> {
    match kind {
        TYPE_NEW_SERVER_SHOP => Some("newserver_shop_template"),
        TYPE_BLACK_FRIDAY_SHOP => Some("blackfriday_shop_template"),
        _ => None,
    }
}

fn array_u32(value: Option<&Value>) -> Vec<u32> {
    value
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_u64)
        .filter_map(|n| u32::try_from(n).ok())
        .collect()
}

fn goods_ids(template: &Value) -> Vec<u32> {
    match template.get("config_data") {
        Some(Value::String(value)) => serde_json::from_str::<Value>(value)
            .ok()
            .as_ref()
            .map(|value| array_u32(Some(value)))
            .unwrap_or_default(),
        value => array_u32(value),
    }
}

pub fn shop(ctx: &Ctx<'_>, commander: Commander, req: proto::Cs26041) -> Option<proto::Sc26042> {
    let Some((kind, info, template)) = activity(ctx, req.act_id) else {
        return Some(proto::Sc26042 {
            result: 1,
            start_time: 0,
            stop_time: 0,
            goods: Vec::new(),
        });
    };
    let Some(table_name) = shop_table(kind) else {
        return Some(proto::Sc26042 {
            result: 1,
            start_time: 0,
            stop_time: 0,
            goods: Vec::new(),
        });
    };
    let state = ctx.player_state?;
    let document = state.read(Some(commander.0), Clone::clone)?;
    let start = shop_start_time(template, info.stop_time, &document.region);
    if ctx.clock.unix_seconds() < start {
        return Some(proto::Sc26042 {
            result: SHOP_FAILURE,
            start_time: 0,
            stop_time: 0,
            goods: Vec::new(),
        });
    }
    let purchased = document.activity_shop_purchases.unwrap_or_default();
    let ids = goods_ids(template);
    let mut goods = Vec::new();
    for id in ids {
        if let Some(config) = ctx.gamedata?.world_config(table_name, id) {
            let limit = val(config, "goods_purchase_limit");
            let used = purchased
                .bought
                .get(&req.act_id)
                .and_then(|v| v.get(&id))
                .copied()
                .unwrap_or_default();
            goods.push(proto::ActGoodsInfo {
                id,
                count: limit.saturating_sub(used),
                bought_record: purchased
                    .selected
                    .get(&req.act_id)
                    .and_then(|v| v.get(&id))
                    .cloned()
                    .unwrap_or_default(),
            });
        }
    }
    Some(proto::Sc26042 {
        result: 0,
        start_time: start,
        stop_time: info.stop_time,
        goods,
    })
}

fn val(value: &Value, field: &str) -> u32 {
    value
        .get(field)
        .and_then(Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
        .unwrap_or_default()
}

fn shop_start_time(template: &Value, stop_time: u32, region: &str) -> u32 {
    fn find_new_user_days(value: &Value) -> Option<u32> {
        match value {
            Value::Array(values) => {
                if values.first().and_then(Value::as_str) == Some("newuser") {
                    return values
                        .get(2)
                        .and_then(Value::as_u64)
                        .and_then(|v| u32::try_from(v).ok());
                }
                values.iter().find_map(find_new_user_days)
            }
            Value::Object(values) => values.values().find_map(find_new_user_days),
            _ => None,
        }
    }
    let time = template.get("time").and_then(|value| match value {
        Value::String(encoded) => serde_json::from_str(encoded).ok(),
        value => Some(value.clone()),
    });
    fn find_timer_start(value: &Value, region: &str) -> Option<u32> {
        match value {
            Value::Array(values) if values.first().and_then(Value::as_str) == Some("timer") => {
                crate::activity::permanent::timer_timestamp(values.get(1)?, region)
            }
            Value::Array(values) => values
                .iter()
                .find_map(|value| find_timer_start(value, region)),
            Value::Object(values) => values
                .values()
                .find_map(|value| find_timer_start(value, region)),
            _ => None,
        }
    }
    let new_user_start = time
        .as_ref()
        .and_then(find_new_user_days)
        .map(|days| stop_time.saturating_sub(days.saturating_mul(86_400)));
    let timer_start = time
        .as_ref()
        .and_then(|value| find_timer_start(value, region));
    new_user_start.unwrap_or(0).max(timer_start.unwrap_or(0))
}

fn already_selected(
    shop: &ShopState,
    activity: u32,
    goods: u32,
    selected: &[proto::ActGoodsBuy],
) -> bool {
    let bought = shop
        .selected
        .get(&activity)
        .and_then(|rows| rows.get(&goods));
    selected
        .iter()
        .any(|item| bought.is_some_and(|ids| ids.contains(&item.itemid)))
}

fn pay_shop_price(
    inventory: &Inventory,
    ledger: &crate::inventory::ledger::Ledger,
    currency: u32,
    price: u32,
) -> Result<crate::inventory::ledger::Ledger, crate::inventory::ledger::InventoryError> {
    if price == 0 {
        return Ok(ledger.clone());
    }
    inventory.spend(
        ledger,
        &[Cost {
            kind: DropKind::Resource,
            id: currency,
            count: u64::from(price),
        }],
    )
}

pub fn shop_buy(
    ctx: &Ctx<'_>,
    commander: Commander,
    req: proto::Cs26043,
) -> Option<Reply<proto::Sc26044>> {
    let fail = || {
        proto::Sc26044 {
            result: SHOP_FAILURE,
            drop_list: Vec::new(),
        }
        .into()
    };
    let Some((kind, info, template)) = activity(ctx, req.act_id) else {
        return Some(fail());
    };
    let Some(table_name) = shop_table(kind) else {
        return Some(fail());
    };
    if !goods_ids(template).contains(&req.goodsid) {
        return Some(fail());
    }
    let data = ctx.gamedata?;
    let config = data.world_config(table_name, req.goodsid)?;
    let region = ctx
        .player_state?
        .read(Some(commander.0), |doc| doc.region.clone())?;
    let start = shop_start_time(template, info.stop_time, &region);
    let unlock = if kind == TYPE_NEW_SERVER_SHOP {
        val(config, "unlock_time")
    } else {
        0
    };
    if ctx.clock.unix_seconds() < start.saturating_add(unlock) {
        return Some(fail());
    }
    let goods = array_u32(config.get("goods"));
    if goods.is_empty() || val(config, "resource_category") != 1 {
        return Some(fail());
    }
    let goods_type = val(config, "goods_type");
    let times = if goods_type == 2 || goods_type == 4 {
        if req.selected.is_empty()
            || req
                .selected
                .iter()
                .any(|s| !goods.contains(&s.itemid) || s.count == 0)
        {
            return Some(fail());
        }
        if goods_type == 4 {
            let mut seen = std::collections::BTreeSet::new();
            if req
                .selected
                .iter()
                .any(|selected| selected.count != 1 || !seen.insert(selected.itemid))
            {
                return Some(fail());
            }
        }
        req.selected.iter().map(|s| s.count).sum::<u32>()
    } else {
        if req.selected.len() != 1 || req.selected[0].itemid != goods[0] {
            return Some(fail());
        }
        req.selected[0].count
    };
    if times == 0 {
        return Some(fail());
    }
    let limit = val(config, "goods_purchase_limit");
    let state = ctx.player_state?;
    let snapshot = ctx.snapshot?;
    let inventory = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    let wrote = state.write(Some(commander.0), |doc| {
        let mut shop = doc.activity_shop_purchases.clone().unwrap_or_default();
        if goods_type == 4 && already_selected(&shop, req.act_id, req.goodsid, &req.selected) {
            return Err(());
        }
        let bought = shop
            .bought
            .entry(req.act_id)
            .or_default()
            .entry(req.goodsid)
            .or_default();
        if bought.saturating_add(times) > limit {
            return Err(());
        }
        *bought += times;
        let price = val(config, "resource_num")
            .saturating_sub(val(config, "discount"))
            .saturating_mul(times);
        let mut ledger = pay_shop_price(
            &inventory,
            &doc.inventory.clone().unwrap_or_default(),
            val(config, "resource_type"),
            price,
        )
        .map_err(|_| ())?;
        let mut drops = Vec::new();
        let item_type = val(config, "type");
        let count_each = val(config, "num");
        if goods_type == 2 || goods_type == 4 {
            for selection in &req.selected {
                let count = selection.count.saturating_mul(count_each);
                drops.push(Drop {
                    kind: DropKind::from_lua(item_type),
                    id: selection.itemid,
                    count: u64::from(count),
                });
                if goods_type == 4 {
                    shop.selected
                        .entry(req.act_id)
                        .or_default()
                        .entry(req.goodsid)
                        .or_default()
                        .push(selection.itemid);
                }
            }
        } else {
            drops.push(Drop {
                kind: DropKind::from_lua(item_type),
                id: goods[0],
                count: u64::from(count_each.saturating_mul(times)),
            });
        }
        let mut ships = Vec::new();
        for drop in &drops {
            match drop.kind {
                DropKind::Resource | DropKind::Item => {
                    ledger = inventory
                        .grant(&ledger, std::slice::from_ref(drop))
                        .map_err(|_| ())?;
                }
                DropKind::Unsupported(_) if kind != TYPE_NEW_SERVER_SHOP => return Err(()),
                DropKind::Unsupported(3) => {
                    data.world_config("equip_data_statistics", drop.id)
                        .ok_or(())?;
                    crate::ship::dockyard::adjust_equipment(
                        doc,
                        drop.id,
                        i64::try_from(drop.count).map_err(|_| ())?,
                    )
                    .ok_or(())?;
                }
                DropKind::Unsupported(4) => {
                    for _ in 0..drop.count {
                        let id = Roster::new(snapshot, ctx.grant, doc)
                            .owned_ids()
                            .last()
                            .into_iter()
                            .chain(snapshot.owned_ship_ids().last())
                            .chain(doc.retired_ships.last())
                            .chain(doc.ship_advancement_removed.last())
                            .copied()
                            .max()
                            .unwrap_or(0)
                            .checked_add(1)
                            .ok_or(())?;
                        let template = data.ship_template(drop.id).ok_or(())?;
                        let ship = crate::shop::protocols::build_ship(
                            data,
                            drop.id,
                            id.max(template.group_type),
                            ctx.clock.unix_seconds(),
                        )
                        .ok_or(())?;
                        doc.support_shop
                            .get_or_insert_with(Default::default)
                            .ships
                            .insert(ship.id, ship.encode_to_vec());
                        ships.push(ship);
                    }
                }
                DropKind::Unsupported(8) => {
                    let row = data
                        .world_config("item_virtual_data_statistics", drop.id)
                        .ok_or(())?;
                    let activity_id = val(row, "link_id");
                    let (kind, info, _) = activity(ctx, activity_id).ok_or(())?;
                    if val(row, "virtual_type") != 22 || kind != TYPE_BUILD_FREE {
                        return Err(());
                    }
                    shop.adjust_tickets(&info, i64::try_from(drop.count).map_err(|_| ())?)
                        .ok_or(())?;
                }
                DropKind::Unsupported(_) => return Err(()),
            }
        }
        doc.inventory = Some(ledger);
        doc.activity_shop_purchases = Some(shop);
        let response = proto::Sc26044 {
            result: 0,
            drop_list: drops
                .into_iter()
                .map(|drop| proto::Dropinfo {
                    r#type: match drop.kind {
                        DropKind::Resource => 1,
                        DropKind::Item => 2,
                        DropKind::Unsupported(id) => id,
                    },
                    id: drop.id,
                    number: drop.count.min(u64::from(u32::MAX)) as u32,
                })
                .collect(),
        };
        let mut reply = Reply::from(response);
        if !ships.is_empty() {
            reply = reply.with_push(12042, &proto::Sc12042 { ship_list: ships });
        }
        Ok::<_, ()>(reply)
    })?;
    Some(wrote.unwrap_or_else(|_| fail()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_prefers_persisted_or_profile_secretary_and_falls_back_safely() {
        let ships = [
            Shipinfo {
                id: 1,
                template_id: 10103,
                ..Default::default()
            },
            Shipinfo {
                id: 2,
                template_id: 20201,
                ..Default::default()
            },
        ];

        assert_eq!(
            summary_character_id(Some(2), None, 0, &ships, &[], None),
            20201
        );
        assert_eq!(
            summary_character_id(Some(2), Some(1), 10103, &ships, &[], None),
            20201
        );
        assert_eq!(
            summary_character_id(None, Some(1), 0, &ships, &[], None),
            10103
        );
        assert_eq!(
            summary_character_id(None, None, 20201, &ships, &[], None),
            20201
        );
        assert_eq!(
            summary_character_id(Some(99999), None, 0, &ships, &[], None),
            10103
        );
        assert_eq!(
            summary_character_id(None, None, 0, &[], &[30301], None),
            30301
        );
        assert_eq!(
            summary_character_id(None, None, 0, &[], &[], Some(40401)),
            40401
        );
    }

    #[test]
    fn reads_shop_goods_from_activity_configuration() {
        let string_config = serde_json::json!({"config_data": "[21,22,23]"});
        let array_config = serde_json::json!({"config_data": [31,32]});
        assert_eq!(goods_ids(&string_config), vec![21, 22, 23]);
        assert_eq!(goods_ids(&array_config), vec![31, 32]);
    }

    #[test]
    fn persists_purchase_counts_and_selectable_history() {
        let mut state = ShopState::default();
        state.bought.entry(10).or_default().insert(20, 2);
        state
            .selected
            .entry(10)
            .or_default()
            .insert(20, vec![31, 32]);
        let encoded = serde_json::to_vec(&state).unwrap();
        let decoded: ShopState = serde_json::from_slice(&encoded).unwrap();
        assert_eq!(decoded.bought[&10][&20], 2);
        assert_eq!(decoded.selected[&10][&20], vec![31, 32]);
    }

    #[test]
    fn virtual_activity_item_persists_and_projects_data1() {
        let info = Activityinfo {
            id: 990031,
            data1: Some(4),
            ..Default::default()
        };
        let mut state = ShopState::default();
        state.add_virtual_item(&info, 2).unwrap();
        let saved: ShopState =
            serde_json::from_slice(&serde_json::to_vec(&state).unwrap()).unwrap();
        let payload = proto::Sc11200 {
            activity_list: vec![info],
            hx_list: vec![123],
        }
        .encode_to_vec();
        let projected =
            proto::Sc11200::decode(saved.project_tickets(&payload).unwrap().as_slice()).unwrap();
        assert_eq!(projected.activity_list[0].data1, Some(6));
        assert_eq!(projected.hx_list, vec![123]);
    }

    #[test]
    fn selectable_purchase_history_is_scoped_to_activity_and_goods() {
        let mut state = ShopState::default();
        state.selected.entry(10).or_default().insert(20, vec![30]);
        let selected = vec![proto::ActGoodsBuy {
            itemid: 30,
            count: 1,
        }];
        assert!(already_selected(&state, 10, 20, &selected));
        assert!(!already_selected(&state, 11, 20, &selected));
        assert!(!already_selected(&state, 10, 21, &selected));
    }

    #[test]
    fn new_user_shop_start_uses_the_activity_window() {
        let template = serde_json::json!({"time": "[[\"newuser\",0,7,0],[\"timer\",0,30]]"});
        assert_eq!(shop_start_time(&template, 2_000_000, "JP"), 1_395_200);
    }

    #[test]
    fn timed_shop_start_respects_server_timezone_and_new_user_window() {
        let timer = serde_json::json!({"time": ["timer", [[2024, 1, 1], [0, 0, 0]], [[2024, 2, 1], [0, 0, 0]]]});
        assert_eq!(shop_start_time(&timer, 1_706_745_600, "JP"), 1_704_034_800);
        let combined = serde_json::json!({"time": [["newuser", 0, 7, 0], ["timer", [[2024, 1, 1], [0, 0, 0]], [[2024, 2, 1], [0, 0, 0]]]]});
        assert_eq!(
            shop_start_time(&combined, 1_704_124_800, "JP"),
            1_704_034_800
        );
    }

    #[test]
    fn free_shop_goods_can_be_granted_without_spending() {
        let inventory = Inventory::default();
        let ledger = crate::inventory::ledger::Ledger::default();
        let paid = pay_shop_price(&inventory, &ledger, 1, 0).unwrap();
        let granted = inventory
            .grant(
                &paid,
                &[Drop {
                    kind: DropKind::Item,
                    id: 42,
                    count: 2,
                }],
            )
            .unwrap();
        assert_eq!(inventory.effective(&granted).balance(DropKind::Item, 42), 2);
        assert!(pay_shop_price(&inventory, &ledger, 1, 1).is_err());
    }
}

#[cfg(test)]
mod boss_progress_tests {
    use super::*;

    #[test]
    fn boss_damage_and_milestones_persist_first_reached_time() {
        let mut marks = BossMarks::default();
        assert_eq!(boss_hp(100, 30), 7000);
        assert_eq!(marks.update(1, 2, 7000, 100), (vec![100], 0));
        assert_eq!(
            marks.update(1, 2, boss_hp(100, 100), 200),
            (vec![100, 200, 200, 200], 200)
        );
        let mut restored: BossMarks =
            serde_json::from_slice(&serde_json::to_vec(&marks).unwrap()).unwrap();
        assert_eq!(
            restored.update(1, 2, 0, 300),
            (vec![100, 200, 200, 200], 200)
        );
        assert_eq!(restored.update(1, 3, 10000, 400), (vec![], 0));
    }
}
