use crate::{network::router::Ctx, packet::Packet, proto};
use prost::Message;
use serde::{Deserialize, Serialize};

const CAMPAIGN_DAYS: u32 = 14;
const OFFLINE_DAYS: u32 = 14;
const MIN_RETURN_LEVEL: u32 = 10;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RefluxState {
    pub return_time: u32,
    pub last_offline_time: u32,
    #[serde(alias = "return_level")]
    pub return_lv: u32,
    pub ship_number: u32,
    #[serde(default)]
    pub pt: u32,
    #[serde(default, rename = "sign_count", alias = "sign_cnt")]
    pub sign_cnt: u32,
    #[serde(default)]
    pub sign_last_time: u32,
    #[serde(default)]
    pub pt_stage: u32,
}

impl RefluxState {
    pub fn valid(&self) -> bool {
        self.return_time != 0 && self.return_lv != 0
    }
}

pub struct Data;

impl Packet for Data {
    const REQUEST: u16 = 11751;
    const RESPONSE: u16 = 11752;
    type Request = proto::Cs11751;
    type Response = proto::Sc11752;
}

pub struct Sign;

impl Packet for Sign {
    const REQUEST: u16 = 11753;
    const RESPONSE: u16 = 11754;
    type Request = proto::Cs11753;
    type Response = proto::Sc11754;
}

pub struct PointAward;

impl Packet for PointAward {
    const REQUEST: u16 = 11755;
    const RESPONSE: u16 = 11756;
    type Request = proto::Cs11755;
    type Response = proto::Sc11756;
}

pub fn data(
    ctx: &Ctx<'_>,
    commander: crate::network::router::Commander,
    _request: proto::Cs11751,
) -> Option<proto::Sc11752> {
    let now = ctx.clock.unix_seconds();
    let return_level = ctx
        .snapshot
        .and_then(|snapshot| {
            snapshot
                .payload(11003)
                .and_then(|payload| proto::Sc11003::decode(payload).ok())
                .map(|player| player.level.max(MIN_RETURN_LEVEL))
        })
        .unwrap_or(MIN_RETURN_LEVEL);
    let state = match ctx.player_state {
        Some(player) => player
            .write(Some(commander.0), |doc| {
                doc.reflux.get_or_insert_with(|| RefluxState {
                    return_time: now,
                    last_offline_time: now.saturating_sub(OFFLINE_DAYS * 86_400),
                    return_lv: return_level,
                    ship_number: 0,
                    pt: 0,
                    sign_cnt: 0,
                    sign_last_time: 0,
                    pt_stage: 0,
                });
                Ok::<_, ()>(doc.reflux.clone().unwrap_or_default())
            })?
            .ok()?,
        None => RefluxState {
            return_time: now,
            last_offline_time: now.saturating_sub(OFFLINE_DAYS * 86_400),
            return_lv: return_level,
            ship_number: 0,
            pt: 0,
            sign_cnt: 0,
            sign_last_time: 0,
            pt_stage: 0,
        },
    };
    let active = now < state.return_time.saturating_add(CAMPAIGN_DAYS * 86_400);
    Some(proto::Sc11752 {
        active: u32::from(active),
        return_lv: Some(state.return_lv),
        return_time: Some(state.return_time),
        ship_number: Some(state.ship_number),
        last_offline_time: Some(state.last_offline_time),
        pt: Some(state.pt),
        sign_cnt: Some(state.sign_cnt),
        sign_last_time: Some(state.sign_last_time),
        pt_stage: Some(state.pt_stage),
    })
}

fn server_day_anchor(ctx: &Ctx<'_>) -> u32 {
    ctx.snapshot
        .and_then(|snapshot| {
            snapshot
                .frame(11000)
                .and_then(|frame| proto::Sc11000::decode(frame.payload.as_slice()).ok())
                .map(|time| time.monday_0oclock_timestamp)
        })
        .unwrap_or_default()
}

fn same_server_day(first: u32, second: u32, monday_anchor: u32) -> bool {
    first.saturating_sub(monday_anchor) / 86_400 == second.saturating_sub(monday_anchor) / 86_400
}

fn level_bracket(row: &serde_json::Value, level: u32) -> Option<usize> {
    row.get("level")?.as_array()?.iter().position(|bracket| {
        bracket.as_array().is_some_and(|values| {
            let min = values
                .first()
                .and_then(serde_json::Value::as_u64)
                .unwrap_or(u64::MAX) as u32;
            let max = values
                .get(1)
                .and_then(serde_json::Value::as_u64)
                .unwrap_or_default() as u32;
            min <= level && level <= max
        })
    })
}

fn drops(value: &serde_json::Value) -> Vec<proto::Dropinfo> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|row| {
            let values = row.as_array()?;
            Some(proto::Dropinfo {
                r#type: u32::try_from(values.first()?.as_u64()?).ok()?,
                id: u32::try_from(values.get(1)?.as_u64()?).ok()?,
                number: u32::try_from(values.get(2)?.as_u64()?).ok()?,
            })
        })
        .collect()
}

pub(crate) fn claim_task_rewards(
    data: &crate::player::gamedata::GameData,
    state: &mut RefluxState,
    task_ids: &[u32],
    now: u32,
) -> Vec<proto::Dropinfo> {
    if now >= state.return_time.saturating_add(CAMPAIGN_DAYS * 86_400) {
        return Vec::new();
    }
    let mut awards = Vec::new();
    for task_id in task_ids {
        let Some(row) = data.world_config("return_task_template", *task_id) else {
            continue;
        };
        let reward_date = row
            .get("reward_date")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(u64::MAX) as u32;
        let Some(bracket) = level_bracket(row, state.return_lv) else {
            continue;
        };
        let Some(award_row) = row
            .get("award_display")
            .and_then(serde_json::Value::as_array)
            .and_then(|rows| rows.get(bracket))
        else {
            continue;
        };
        if state.sign_cnt < reward_date {
            continue;
        }
        state.pt = state.pt.saturating_add(
            row.get("pt_award")
                .and_then(serde_json::Value::as_u64)
                .unwrap_or_default() as u32,
        );
        awards.extend(drops(&serde_json::Value::Array(vec![award_row.clone()])));
    }
    awards
}

fn apply_claim(
    ctx: &Ctx<'_>,
    commander: crate::network::router::Commander,
    awards: &[proto::Dropinfo],
    update: impl FnOnce(&mut RefluxState) -> Result<(), ()>,
) -> Option<bool> {
    let player = ctx.player_state?;
    let snapshot = ctx.snapshot?;
    let base = crate::inventory::ledger::Inventory::from_login(
        snapshot.payload(11003)?,
        snapshot.payload(15001)?,
    )?;
    let result = player.write(Some(commander.0), |doc| {
        let mut ledger = doc.inventory.clone().unwrap_or_default();
        let grants = awards
            .iter()
            .filter_map(|award| {
                let kind = match award.r#type {
                    1 => crate::inventory::ledger::DropKind::Resource,
                    2 => crate::inventory::ledger::DropKind::Item,
                    _ => return None,
                };
                Some(crate::inventory::ledger::Drop {
                    kind,
                    id: award.id,
                    count: u64::from(award.number),
                })
            })
            .collect::<Vec<_>>();
        ledger = base.grant(&ledger, &grants).map_err(|_| ())?;
        doc.inventory = Some(ledger);
        let state = doc.reflux.as_mut().ok_or(())?;
        update(state)
    })?;
    Some(result.is_ok())
}

pub fn sign(
    ctx: &Ctx<'_>,
    commander: crate::network::router::Commander,
    _request: proto::Cs11753,
) -> Option<proto::Sc11754> {
    let now = ctx.clock.unix_seconds();
    let monday_anchor = server_day_anchor(ctx);
    let state = ctx
        .player_state?
        .read(Some(commander.0), |doc| doc.reflux.clone())??;
    let mut result = proto::Sc11754 {
        result: 1,
        award_list: Vec::new(),
    };
    if now < state.return_time.saturating_add(CAMPAIGN_DAYS * 86_400)
        && state.sign_cnt < 14
        && (state.sign_last_time == 0 || !same_server_day(state.sign_last_time, now, monday_anchor))
    {
        result.award_list = match ctx.gamedata {
            Some(data) => {
                let row = data.world_config("return_sign_template", state.sign_cnt + 1)?;
                let bracket = level_bracket(row, state.return_lv)?;
                drops(row.get("award_display")?.as_array()?.get(bracket)?)
            }
            None => vec![proto::Dropinfo {
                r#type: 1,
                id: 2,
                number: 100,
            }],
        };
        let expected_sign_cnt = state.sign_cnt;
        let saved = apply_claim(ctx, commander, &result.award_list, |state| {
            if now >= state.return_time.saturating_add(CAMPAIGN_DAYS * 86_400)
                || state.sign_cnt != expected_sign_cnt
                || state.sign_cnt >= 14
                || (state.sign_last_time != 0
                    && same_server_day(state.sign_last_time, now, monday_anchor))
            {
                return Err(());
            }
            state.sign_cnt += 1;
            state.sign_last_time = now;
            Ok(())
        })?;
        result.result = u32::from(!saved);
    }
    Some(result)
}

pub fn point_award(
    ctx: &Ctx<'_>,
    commander: crate::network::router::Commander,
    _request: proto::Cs11755,
) -> Option<proto::Sc11756> {
    let now = ctx.clock.unix_seconds();
    let state = ctx
        .player_state?
        .read(Some(commander.0), |doc| doc.reflux.clone())??;
    let mut result = proto::Sc11756 {
        result: 1,
        award_list: Vec::new(),
    };
    if now < state.return_time.saturating_add(CAMPAIGN_DAYS * 86_400)
        && let Some(data) = ctx.gamedata
        && let Some(row) = data.world_config("return_pt_template", state.pt_stage + 1)
        && state.pt
            >= row
                .get("pt_require")
                .and_then(serde_json::Value::as_u64)
                .unwrap_or(u64::MAX) as u32
        && let Some(bracket) = level_bracket(row, state.return_lv)
        && let Some(award_rows) = row
            .get("award_display")
            .and_then(serde_json::Value::as_array)
        && let Some(award_row) = award_rows.get(bracket)
    {
        result.award_list = drops(&serde_json::Value::Array(vec![award_row.clone()]));
        let expected_stage = state.pt_stage;
        let required = row
            .get("pt_require")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(u64::MAX) as u32;
        let saved = apply_claim(ctx, commander, &result.award_list, |state| {
            if now >= state.return_time.saturating_add(CAMPAIGN_DAYS * 86_400)
                || state.pt_stage != expected_stage
                || state.pt < required
            {
                return Err(());
            }
            state.pt_stage += 1;
            Ok(())
        })?;
        result.result = u32::from(!saved);
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn return_campaign_data_uses_saved_progress() {
        let state = RefluxState {
            return_time: 10,
            last_offline_time: 1,
            return_lv: 70,
            ship_number: 5,
            pt: 450,
            sign_cnt: 4,
            sign_last_time: 20,
            pt_stage: 2,
        };
        let encoded = serde_json::to_vec(&state).unwrap();
        let decoded: RefluxState = serde_json::from_slice(&encoded).unwrap();
        assert_eq!(decoded.pt, 450);
        assert_eq!(decoded.sign_cnt, 4);
        assert_eq!(decoded.pt_stage, 2);
    }

    #[test]
    fn sign_in_uses_server_day_boundary() {
        let anchor = 1_606_057_200;
        let boundary = anchor + 86_400;
        assert!(same_server_day(boundary + 1, boundary + 100, anchor));
        assert!(!same_server_day(boundary - 1, boundary + 1, anchor));
    }

    #[test]
    fn selects_return_level_bracket_and_award_drop_shape() {
        let row = serde_json::json!({"level": [[10, 59], [60, 94], [95, 500]]});
        assert_eq!(level_bracket(&row, 70), Some(1));
        assert_eq!(level_bracket(&row, 9), None);
        let award = serde_json::json!([[2, 20001, 6], [1, 2, 1200]]);
        let parsed = drops(&award);
        assert_eq!(parsed.len(), 2);
        assert_eq!(
            (parsed[0].r#type, parsed[0].id, parsed[0].number),
            (2, 20001, 6)
        );
    }
}
