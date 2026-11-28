use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::*,
};
use prost::Message;
use serde_json::Value;

const COLLAB_BOSS_RUSH_TYPE: u64 = 132;
const FULL_BOSS_HP: u32 = 10_000;

pub struct Data;
impl Packet for Data {
    const REQUEST: u16 = 26081;
    const RESPONSE: u16 = 26082;
    type Request = Cs26081;
    type Response = Sc26082;
}

pub struct ActivityItems;
impl Packet for ActivityItems {
    const REQUEST: u16 = 26106;
    const RESPONSE: u16 = 26107;
    type Request = Cs26106;
    type Response = Sc26107;
}

fn number(row: &Value, key: &str) -> u64 {
    row.get(key).and_then(Value::as_u64).unwrap_or(0)
}

fn values(value: &Value, output: &mut Vec<u32>) {
    match value {
        Value::Array(items) => items.iter().for_each(|item| values(item, output)),
        Value::Number(value) => {
            if let Some(value) = value.as_u64().and_then(|value| u32::try_from(value).ok()) {
                output.push(value);
            }
        }
        _ => {}
    }
}

fn is_open(ctx: &Ctx<'_>, act_id: u32) -> bool {
    let Some(snapshot) = ctx.snapshot else {
        return false;
    };
    let Some(payload) = snapshot.payload(11200) else {
        return false;
    };
    let Ok(activity_list) = Sc11200::decode(payload) else {
        return false;
    };
    activity_list
        .activity_list
        .iter()
        .any(|activity| activity.id == act_id && activity.stop_time > ctx.clock.unix_seconds())
}

pub fn data(ctx: &Ctx<'_>, _commander: Commander, req: Cs26081) -> Option<Sc26082> {
    let activity = ctx
        .gamedata
        .and_then(|data| data.world_config("activity_template", req.act_id));
    if !is_open(ctx, req.act_id)
        || activity.is_none_or(|row| number(row, "type") != COLLAB_BOSS_RUSH_TYPE)
    {
        return Some(Sc26082 {
            result: 1,
            boss_list: Vec::new(),
        });
    }
    let mut series_ids = Vec::new();
    if let Some(config) = activity.and_then(|row| row.get("config_data")) {
        values(config, &mut series_ids);
    }
    series_ids.sort_unstable();
    series_ids.dedup();
    let boss_list = series_ids
        .into_iter()
        .filter_map(|series_id| {
            let data = ctx.gamedata?;
            let series = data.world_config("extraenemy_series_template", series_id)?;
            let mut boss_ids = Vec::new();
            if let Some(bosses) = series.get("boss_id") {
                values(bosses, &mut boss_ids);
            }
            boss_ids.first().copied().map(|id| Boss4th {
                id,
                boss_hp: FULL_BOSS_HP,
                death: 0,
                hour_traffic: 0,
                hour_off: 0,
            })
        })
        .collect();
    Some(Sc26082 {
        result: 0,
        boss_list,
    })
}

pub fn activity_items(_ctx: &Ctx<'_>, _commander: Commander, _req: Cs26106) -> Option<Sc26107> {
    Some(Sc26107 {
        ret: 0,
        item_list: Vec::new(),
    })
}
