use crate::proto::{
    Cs30018, Cs40001, Cs40003, Cs40007, QuickReward, Sc30019, Sc40002, Sc40004, Sc40008,
};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BattlePacketState {
    #[serde(default)]
    pub quick_stages: BTreeSet<u32>,
    #[serde(default)]
    pub quick_day: u32,
    #[serde(default)]
    pub quick_counts: std::collections::BTreeMap<u32, u32>,
    #[serde(default)]
    pub quick_periods: std::collections::BTreeMap<u32, u32>,
}

const SERVER_DAY_OFFSET_SECONDS: u32 = 9 * 60 * 60;
const DAILY_UNSPECIFIED_GOLD: u32 = 9;
const DAILY_UNSPECIFIED_ITEM_COUNT: u32 = 1;
const SCENARIO_GOLD: u32 = 9;
const SCENARIO_BOSS_GOLD: u32 = 44;
const SCENARIO_RANK_PERCENT: [u32; 5] = [10, 10, 80, 100, 120];

fn scenario_ship_exp(base: u32, score: u32, energy: u32, flagship: bool, mvp: bool) -> u32 {
    let rank = SCENARIO_RANK_PERCENT
        .get(score as usize)
        .copied()
        .unwrap_or(0);
    let morale = if energy == 0 {
        50
    } else if energy > 120 {
        120
    } else {
        100
    };
    let roles = if flagship { 150 } else { 100 } * if mvp { 200 } else { 100 };
    (u64::from(base) * 2 * u64::from(rank) * morale * roles / 100_000_000) as u32
}

fn scenario_gold(score: u32, boss: bool) -> Vec<crate::proto::Dropinfo> {
    if score <= 1 {
        return Vec::new();
    }
    vec![crate::proto::Dropinfo {
        r#type: 1,
        id: 1,
        number: if boss {
            SCENARIO_BOSS_GOLD
        } else {
            SCENARIO_GOLD
        },
    }]
}

fn unlock_quick_stage(state: &mut BattlePacketState, system: u32, stage: u32, score: u32) {
    if system == 2 && score >= 4 {
        state.quick_stages.insert(stage);
    }
}

impl BattlePacketState {
    pub fn valid(&self) -> bool {
        self.quick_stages.len() <= 10_000
            && self.quick_counts.len() <= 10_000
            && self.quick_periods.len() <= 10_000
            && self.quick_counts.values().all(|count| *count <= 100)
    }
}

pub fn love_letter_repair(
    _ctx: &crate::router::Ctx<'_>,
    _commander: crate::router::Commander,
    _request: Cs30018,
) -> Option<Sc30019> {
    Some(Sc30019 {
        ret: 7,
        drop_list: Vec::new(),
    })
}

pub fn battle_begin(
    ctx: &crate::router::Ctx<'_>,
    commander: crate::router::Commander,
    request: Cs40001,
) -> Option<Sc40002> {
    let valid = request.system != 1
        || ctx
            .player_state
            .and_then(|state| {
                state.write(Some(commander.0), |doc| {
                    Ok::<_, ()>(crate::chapter_packets::battle_fleet(
                        doc,
                        request.data,
                        &request.ship_id_list,
                    ))
                })
            })
            .and_then(Result::ok)
            .unwrap_or(false);
    Some(Sc40002 {
        result: u32::from(!valid),
        key: Some(ctx.clock.unix_seconds() % 10_000),
        drop_performance: Vec::new(),
    })
}

pub fn battle_finish(
    ctx: &crate::router::Ctx<'_>,
    commander: crate::router::Commander,
    request: Cs40003,
) -> Option<Sc40004> {
    let mut valid = request.system != 1;
    let mut drops = Vec::new();
    let mut ship_exps = Vec::new();
    let mut mvp = 0;
    if let Some(state) = ctx.player_state {
        let outcome = state.write(Some(commander.0), |doc| {
            if request.system == 1 {
                let ids = request
                    .statistics
                    .iter()
                    .map(|stat| stat.ship_id)
                    .collect::<Vec<_>>();
                if !crate::chapter_packets::battle_fleet(doc, request.data, &ids) {
                    return Err(());
                }
                let rewards = scenario_gold(
                    request.score.unwrap_or_default(),
                    crate::chapter_packets::battle_is_boss(doc, request.data),
                );
                let snapshot = ctx.snapshot.ok_or(())?;
                let flagship = crate::chapter_packets::battle_flagship(doc, request.data);
                let config = ctx.gamedata.ok_or(())?;
                let base_exp = config
                    .world_config("expedition_data_template", request.data)
                    .and_then(|row| row.get("exp"))
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0) as u32;
                mvp = request
                    .statistics
                    .iter()
                    .max_by_key(|stat| stat.damage_cause)
                    .map_or(0, |stat| stat.ship_id);
                let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
                let mut updated = Vec::new();
                for stat in &request.statistics {
                    let bytes = roster.ship_bytes(stat.ship_id).ok_or(())?;
                    let mut ship = doc
                        .academy
                        .as_ref()
                        .and_then(|academy| academy.ship_updates.get(&stat.ship_id))
                        .and_then(|bytes| crate::proto::Shipinfo::decode(bytes.as_slice()).ok())
                        .or_else(|| crate::proto::Shipinfo::decode(bytes.as_slice()).ok())
                        .ok_or(())?;
                    let exp = scenario_ship_exp(
                        base_exp,
                        request.score.unwrap_or_default(),
                        ship.energy,
                        flagship == Some(ship.id),
                        mvp == ship.id,
                    );
                    crate::naval_academy::add_ship_exp(&mut ship, exp, config).ok_or(())?;
                    ship_exps.push(crate::proto::ShipExp {
                        ship_id: ship.id,
                        exp,
                        intimacy: 10_000,
                        energy: 0,
                    });
                    updated.push(ship);
                }
                let inventory = crate::inventory::Inventory::from_login(
                    snapshot.payload(11003).ok_or(())?,
                    snapshot.payload(15001).ok_or(())?,
                )
                .ok_or(())?;
                let grants = rewards
                    .iter()
                    .map(|drop| crate::inventory::Drop {
                        kind: crate::inventory::DropKind::Resource,
                        id: drop.id,
                        count: u64::from(drop.number),
                    })
                    .collect::<Vec<_>>();
                let ledger = inventory
                    .grant(&doc.inventory.clone().unwrap_or_default(), &grants)
                    .map_err(|_| ())?;
                valid = crate::chapter_packets::settle_battle(
                    doc,
                    request.data,
                    request.score.unwrap_or_default(),
                    &request.statistics,
                );
                if !valid {
                    return Err(());
                }
                doc.inventory = Some(ledger);
                let academy = doc.academy.get_or_insert_with(Default::default);
                for ship in updated {
                    academy.ship_updates.insert(ship.id, ship.encode_to_vec());
                }
                drops = rewards;
            }
            if request.score.unwrap_or_default() > 1
                && let Some(snapshot) = ctx.snapshot
            {
                let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
                let ids = request
                    .statistics
                    .iter()
                    .map(|item| item.ship_id)
                    .filter(|id| roster.owned_ids().contains(id))
                    .collect::<Vec<_>>();
                crate::ship_phantom::record_victories(doc, ids);
            }
            let mut battle = doc.battle_packets.clone().unwrap_or_default();
            unlock_quick_stage(
                &mut battle,
                request.system,
                request.data,
                request.score.unwrap_or_default(),
            );
            doc.battle_packets = Some(battle);
            Ok::<_, ()>(())
        });
        if request.system == 1 {
            valid = matches!(outcome, Some(Ok(())));
            if !valid {
                drops.clear();
                ship_exps.clear();
                mvp = 0;
            }
        }
    }
    Some(Sc40004 {
        result: u32::from(!valid),
        drop_info: drops,
        extra_drop_info: Vec::new(),
        player_exp: 0,
        ship_exp_list: ship_exps,
        mvp,
        commander_exp: Vec::new(),
        hp_drop_info: Vec::new(),
    })
}

pub(crate) fn project_daily(
    payload: &[u8],
    state: &BattlePacketState,
    now: u32,
) -> Option<Vec<u8>> {
    use shokaku_core::wire::{WireField, WireMessage, WireValue};
    let mut message = WireMessage::parse(payload)?;
    message.fields.retain(|field| {
        if field.tag != 1 {
            return true;
        }
        let WireValue::LengthDelimited(bytes) = &field.value else {
            return true;
        };
        let Some(row) = WireMessage::parse(bytes) else {
            return true;
        };
        !row.varint(1)
            .is_some_and(|id| state.quick_periods.contains_key(&(id as u32)))
    });
    for (&id, &expiry) in &state.quick_periods {
        let mut row = WireMessage::default();
        row.set_varint(1, u64::from(id));
        row.set_varint(
            2,
            u64::from(if now < expiry {
                state.quick_counts.get(&id).copied().unwrap_or(0)
            } else {
                0
            }),
        );
        message.fields.push(WireField {
            tag: 1,
            value: WireValue::LengthDelimited(row.encode()),
        });
    }
    for &id in &state.quick_stages {
        if !message
            .fields
            .iter()
            .any(|field| field.tag == 5 && field.value == WireValue::Varint(u64::from(id)))
        {
            message.fields.push(WireField {
                tag: 5,
                value: WireValue::Varint(u64::from(id)),
            });
        }
    }
    Some(message.encode())
}

fn lua_list(value: &serde_json::Value) -> Vec<&serde_json::Value> {
    if let Some(values) = value.as_array() {
        return values.iter().collect();
    }
    if let Some(values) = value.as_object() {
        let mut entries: Vec<_> = values
            .iter()
            .filter_map(|(key, value)| key.parse::<usize>().ok().map(|index| (index, value)))
            .collect();
        entries.sort_unstable_by_key(|entry| entry.0);
        return entries.into_iter().map(|entry| entry.1).collect();
    }
    Vec::new()
}

fn daily_rewards(row: &serde_json::Value, random: u32) -> Vec<crate::proto::Dropinfo> {
    let mut drops = Vec::new();
    let mut chances = Vec::new();
    for entry in row.get("award_display").map(lua_list).unwrap_or_default() {
        let values = lua_list(entry);
        let Some(kind) = values
            .first()
            .and_then(|v| v.as_u64())
            .and_then(|n| u32::try_from(n).ok())
        else {
            continue;
        };
        let Some(id) = values
            .get(1)
            .and_then(|v| v.as_u64())
            .and_then(|n| u32::try_from(n).ok())
        else {
            continue;
        };
        if kind != 1 && kind != 2 {
            continue;
        }
        let Some(amount) = values.get(2) else {
            continue;
        };
        let mut count = amount.as_u64().and_then(|n| u32::try_from(n).ok());
        if let Some(text) = amount.as_str() {
            if let Some(chance) = text
                .strip_suffix("%chance")
                .or_else(|| text.strip_suffix("%出現"))
            {
                if let Ok(chance) = chance.parse::<u32>() {
                    chances.push((kind, id, chance));
                }
                continue;
            }
            count = text
                .split('~')
                .next()
                .and_then(|value| value.parse().ok())
                .or(Some(if id == 59001 {
                    DAILY_UNSPECIFIED_GOLD
                } else {
                    DAILY_UNSPECIFIED_ITEM_COUNT
                }));
        }
        if let Some(number) = count.filter(|n| *n > 0) {
            drops.push(crate::proto::Dropinfo {
                r#type: kind,
                id,
                number,
            });
        }
    }
    let total: u32 = chances.iter().map(|(_, _, chance)| chance).sum();
    let mut cursor = random % 100;
    for (kind, id, chance) in chances {
        let selected = if total == 100 {
            if cursor < chance {
                cursor = 100;
                true
            } else {
                cursor = cursor.saturating_sub(chance);
                false
            }
        } else {
            random.wrapping_mul(1_664_525).wrapping_add(id) % 100 < chance
        };
        if selected {
            drops.push(crate::proto::Dropinfo {
                r#type: kind,
                id,
                number: 1,
            });
        }
    }
    drops
}

fn resolve_daily_rewards(
    data: &crate::gamedata::GameData,
    drops: Vec<crate::proto::Dropinfo>,
    random: u32,
) -> Vec<crate::proto::Dropinfo> {
    let mut resolved = Vec::new();
    for drop in drops {
        if drop.r#type != 2 || data.world_config("item_data_statistics", drop.id).is_some() {
            resolved.push(drop);
            continue;
        }
        if drop.id == 59001 {
            resolved.push(crate::proto::Dropinfo {
                r#type: 1,
                id: 1,
                number: drop.number,
            });
            continue;
        }
        let Some(pool) = data
            .world_config("item_virtual_data_statistics", drop.id)
            .and_then(|row| row.get("display_icon"))
        else {
            continue;
        };
        let choices: Vec<_> = lua_list(pool)
            .into_iter()
            .filter_map(|entry| {
                let values = lua_list(entry);
                let kind = values.first()?.as_u64()? as u32;
                let id = values.get(1)?.as_u64()? as u32;
                (kind == 2 && data.world_config("item_data_statistics", id).is_some())
                    .then_some((kind, id))
            })
            .collect();
        if !choices.is_empty() {
            let (kind, id) = choices[random as usize % choices.len()];
            resolved.push(crate::proto::Dropinfo {
                r#type: kind,
                id,
                number: drop.number,
            });
        }
    }
    resolved
}

pub fn daily_quick_battle(
    ctx: &crate::router::Ctx<'_>,
    commander: crate::router::Commander,
    request: Cs40007,
) -> Option<Sc40008> {
    Some(
        daily_quick_inner(ctx, commander, request).unwrap_or(Sc40008 {
            result: 1,
            reward_list: Vec::new(),
        }),
    )
}

fn daily_quick_inner(
    ctx: &crate::router::Ctx<'_>,
    commander: crate::router::Commander,
    request: Cs40007,
) -> Option<Sc40008> {
    let fail = || Sc40008 {
        result: 1,
        reward_list: Vec::new(),
    };
    if request.system != 2 || request.cnt == 0 {
        return Some(fail());
    }
    let data = ctx.gamedata?;
    let (daily_id, daily, min_level) =
        data.world_configs("expedition_daily_template")
            .find_map(|(id, row)| {
                lua_list(row.get("expedition_and_lv_limit_list")?)
                    .into_iter()
                    .find_map(|entry| {
                        let pair = lua_list(entry);
                        if pair.first()?.as_u64()? == u64::from(request.id) {
                            Some((id, row, pair.get(1)?.as_u64()? as u32))
                        } else {
                            None
                        }
                    })
            })?;
    let limit = daily.get("limit_time")?.as_u64()? as u32;
    let today = ctx
        .clock
        .unix_seconds()
        .saturating_add(SERVER_DAY_OFFSET_SECONDS)
        / 86_400;
    let weekday = (today + 3) % 7 + 1;
    let open = daily.get("weekday").map(lua_list).is_some_and(|days| {
        days.is_empty()
            || days
                .iter()
                .any(|day| day.as_u64() == Some(u64::from(weekday)))
    });
    let snapshot = ctx.snapshot?;
    if !open || snapshot.authenticated_profile(commander.0)?.level < min_level {
        return Some(fail());
    }
    let period = if daily.get("limit_type").and_then(|v| v.as_u64()) == Some(2) {
        ((today + 3) / 7 * 7 + 4) * 86_400 - SERVER_DAY_OFFSET_SECONDS
    } else {
        (today + 1) * 86_400 - SERVER_DAY_OFFSET_SECONDS
    };
    let row = data.world_config("expedition_data_template", request.id)?;
    let inventory = crate::inventory::Inventory::from_login(
        snapshot.payload(11003)?,
        snapshot.payload(15001)?,
    )?;
    let base = snapshot
        .payload(13201)
        .and_then(shokaku_core::wire::WireMessage::parse);
    let base_unlocked = base.as_ref().is_some_and(|message| {
        message.fields.iter().any(|field| {
            field.tag == 5
                && field.value == shokaku_core::wire::WireValue::Varint(u64::from(request.id))
        })
    });
    let base_count = base
        .as_ref()
        .and_then(|message| {
            message.fields.iter().find_map(|field| {
                if field.tag != 1 {
                    return None;
                }
                let shokaku_core::wire::WireValue::LengthDelimited(bytes) = &field.value else {
                    return None;
                };
                let row = shokaku_core::wire::WireMessage::parse(bytes)?;
                (row.varint(1)? == u64::from(daily_id)).then(|| row.varint(2).unwrap_or(0) as u32)
            })
        })
        .unwrap_or(0);
    let mut entropy = [0; 4];
    let _ = getrandom::fill(&mut entropy);
    let seed = u32::from_le_bytes(entropy);
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut battle = doc.battle_packets.clone().unwrap_or_default();
        if !battle.quick_stages.contains(&request.id) && !base_unlocked {
            return Err(());
        }
        if battle.quick_periods.get(&daily_id) != Some(&period) {
            let initial = if battle.quick_periods.contains_key(&daily_id) {
                0
            } else {
                base_count
            };
            battle.quick_counts.insert(daily_id, initial);
            battle.quick_periods.insert(daily_id, period);
        }
        let count = battle.quick_counts.entry(daily_id).or_default();
        if request.cnt > limit.saturating_sub(*count) {
            return Err(());
        }
        let mut ledger = doc.inventory.clone().unwrap_or_default();
        let mut rewards = Vec::new();
        for index in 0..request.cnt {
            let drops = resolve_daily_rewards(
                data,
                daily_rewards(row, seed.wrapping_add(index)),
                seed.wrapping_add(index),
            );
            let grants = drops
                .iter()
                .map(|drop| crate::inventory::Drop {
                    kind: crate::inventory::DropKind::from_lua(drop.r#type),
                    id: drop.id,
                    count: u64::from(drop.number),
                })
                .collect::<Vec<_>>();
            ledger = inventory.grant(&ledger, &grants).map_err(|_| ())?;
            rewards.push(QuickReward {
                drop_list: drops,
                extra_drop_list: Vec::new(),
            });
        }
        *count += request.cnt;
        doc.inventory = Some(ledger);
        doc.battle_packets = Some(battle);
        Ok::<_, ()>(rewards)
    });
    Some(match result {
        Some(Ok(reward_list)) => Sc40008 {
            result: 0,
            reward_list,
        },
        _ => fail(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scenario_gold_matches_victory_and_boss_rewards() {
        assert!(scenario_gold(1, false).is_empty());
        assert_eq!(scenario_gold(4, false)[0].number, 9);
        assert_eq!(scenario_gold(3, true)[0].number, 44);
    }

    #[test]
    fn scenario_experience_uses_rank_morale_and_roles() {
        assert_eq!(scenario_ship_exp(80, 4, 121, false, false), 230);
        assert_eq!(scenario_ship_exp(80, 3, 100, true, true), 480);
        assert_eq!(scenario_ship_exp(80, 1, 0, false, false), 8);
    }

    #[test]
    fn daily_quick_projection_restores_unlocks_and_expires_counts() {
        use shokaku_core::wire::{WireMessage, WireValue};
        let mut state = BattlePacketState::default();
        state.quick_stages.insert(2000);
        state.quick_counts.insert(201, 2);
        state.quick_periods.insert(201, 100);
        let projected = WireMessage::parse(&project_daily(&[], &state, 99).unwrap()).unwrap();
        assert!(
            projected
                .fields
                .iter()
                .any(|field| field.tag == 5 && field.value == WireValue::Varint(2000))
        );
        let WireValue::LengthDelimited(row) = &projected
            .fields
            .iter()
            .find(|field| field.tag == 1)
            .unwrap()
            .value
        else {
            panic!()
        };
        assert_eq!(WireMessage::parse(row).unwrap().varint(2), Some(2));
        let expired = WireMessage::parse(&project_daily(&[], &state, 100).unwrap()).unwrap();
        let WireValue::LengthDelimited(row) = &expired
            .fields
            .iter()
            .find(|field| field.tag == 1)
            .unwrap()
            .value
        else {
            panic!()
        };
        assert_eq!(WireMessage::parse(row).unwrap().varint(2), Some(0));
    }

    #[test]
    fn daily_quick_rewards_use_client_stage_data() {
        let row = serde_json::json!({"award_display": [[2, 54103, "100%出現"], [2, 54104, "2~4"], [2, 59001, "少量"]]});
        let drops = daily_rewards(&row, 0);
        let encoded_row =
            serde_json::json!({"award_display": {"1": {"1": 2, "2": 54103, "3": "100%出現"}}});
        assert_eq!(daily_rewards(&encoded_row, 0)[0].id, 54103);
        assert_eq!(drops.len(), 3);
        assert!(
            drops
                .iter()
                .any(|drop| (drop.id, drop.number) == (54103, 1))
        );
        assert!(
            drops
                .iter()
                .any(|drop| (drop.id, drop.number) == (54104, 2))
        );
    }

    #[test]
    fn daily_quick_requires_a_successful_s_rank_and_returns_each_settlement() {
        let mut state = BattlePacketState::default();
        unlock_quick_stage(&mut state, 2, 1001, 3);
        unlock_quick_stage(&mut state, 1, 1001, 4);
        assert!(state.quick_stages.is_empty());
        unlock_quick_stage(&mut state, 2, 1001, 4);
        assert!(state.quick_stages.contains(&1001));
        assert!(!state.quick_stages.contains(&1002));
        assert_eq!(state.quick_stages.len(), 1);
        assert_ne!(
            (53_999 + SERVER_DAY_OFFSET_SECONDS) / 86_400,
            (54_000 + SERVER_DAY_OFFSET_SECONDS) / 86_400
        );
        assert!(state.valid());
        state.quick_counts.insert(1001, 101);
        assert!(!state.valid());
    }
}
