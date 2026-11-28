use crate::island::config::IslandConfig;
use crate::network::router::{Commander, Ctx};
use crate::proto::{Cs21700, Cs21702, Dropinfo, PbIslandItem, Sc21201, Sc21701, Sc21703};
use prost::Message;

const DAILY_LIMIT: usize = 3;
const REWARD_ITEM: u32 = 1;
const REWARD_AMOUNT: u32 = 100;

pub struct Animation;
impl crate::packet::Packet for Animation {
    const REQUEST: u16 = 21700;
    const RESPONSE: u16 = 21701;
    type Request = Cs21700;
    type Response = Sc21701;
}
pub struct Award;
impl crate::packet::Packet for Award {
    const REQUEST: u16 = 21702;
    const RESPONSE: u16 = 21703;
    type Request = Cs21702;
    type Response = Sc21703;
}

pub fn animation(_: &Ctx<'_>, commander: Commander, req: Cs21700) -> Option<Sc21701> {
    (req.island_id == commander.0).then_some(Sc21701 {
        island_id: req.island_id,
        player_id: commander.0,
        target_id: req.target_id,
        action_id: req.action_id,
    })
}

pub(crate) fn day_end(now: u32, region: &str) -> u32 {
    let anchor = match region {
        "EN" => 1_606_114_800,
        "CN" | "TW" => 1_606_060_800,
        _ => 1_606_057_200,
    };
    crate::island::config::next_boundary(now, anchor, crate::island::config::DAY)
}

pub(crate) fn refresh(snapshot: &mut Sc21201, saved_day: &mut u32, day: u32) {
    if *saved_day != day {
        if let Some(private) = snapshot.island.private_data.as_mut() {
            private.action_feedback_npc_list.clear();
        }
        for ship in &mut snapshot.island.public_data.ship_sys.ship_list {
            ship.skill_use_state = 0;
        }
        *saved_day = day;
    }
}

fn claim(snapshot: &mut Sc21201, config: &IslandConfig, req: &Cs21702) -> Option<Vec<Dropinfo>> {
    if !(101..=108).contains(&req.action_feedback_id)
        && !(201..=207).contains(&req.action_feedback_id)
    {
        return None;
    }
    let private = snapshot.island.private_data.as_mut()?;
    let mut drops = Vec::new();
    if req.npc_id != 0 {
        if !(101..=108).contains(&req.action_feedback_id)
            || private.action_feedback_npc_list.contains(&req.npc_id)
            || private.action_feedback_npc_list.len() >= DAILY_LIMIT
        {
            return None;
        }
        private.action_feedback_npc_list.push(req.npc_id);
        if let Some(item) = private
            .item_list
            .iter_mut()
            .find(|item| item.id == REWARD_ITEM)
        {
            item.num = item.num.saturating_add(REWARD_AMOUNT);
        } else {
            private.item_list.push(PbIslandItem {
                id: REWARD_ITEM,
                num: REWARD_AMOUNT,
            });
        }
        drops.push(Dropinfo {
            r#type: 41,
            id: REWARD_ITEM,
            number: REWARD_AMOUNT,
        });
    }
    if let Some(ship) = snapshot
        .island
        .public_data
        .ship_sys
        .ship_list
        .iter_mut()
        .find(|ship| ship.id == req.ship_id)
        && let Some(character) = config
            .characters
            .get(&ship.id)
            .filter(|c| ship.break_lv >= c.skill_unlock && ship.skill_use_state == 0)
        && let Some(skill) = config.chara_skills.get(&character.skill_id)
        && let Some(effects) = skill
            .skill_effect
            .get(ship.skill_lv.saturating_sub(1) as usize)
    {
        for effect in
            crate::player::gamedata::value_entries_from(effects.clone()).unwrap_or_default()
        {
            let id = effect
                .as_u64()
                .and_then(|v| u32::try_from(v).ok())
                .unwrap_or(0);
            if let Some(buff) = config.buffs.get(&id) {
                let values: Vec<u32> =
                    crate::player::gamedata::value_entries_from(buff.type_use.clone())
                        .unwrap_or_default()
                        .iter()
                        .filter_map(|v| v.as_u64().and_then(|n| u32::try_from(n).ok()))
                        .collect();
                if buff.buff_type == 701 && values.len() >= 2 && ship.power <= values[0] {
                    let max = character.power.saturating_add(
                        character
                            .upgrade_power
                            .iter()
                            .take(ship.break_lv as usize)
                            .sum::<u32>(),
                    );
                    ship.power = ship.power.saturating_add(values[1]).min(max);
                    ship.skill_use_state = 1;
                } else if buff.buff_type == 702 {
                    ship.skill_use_state = 1;
                    if let Some(item) = private
                        .item_list
                        .iter_mut()
                        .find(|item| item.id == REWARD_ITEM)
                    {
                        item.num = item.num.saturating_add(REWARD_AMOUNT);
                    } else {
                        private.item_list.push(PbIslandItem {
                            id: REWARD_ITEM,
                            num: REWARD_AMOUNT,
                        });
                    }
                    drops.push(Dropinfo {
                        r#type: 41,
                        id: REWARD_ITEM,
                        number: REWARD_AMOUNT,
                    });
                }
            }
        }
    }
    Some(drops)
}

pub fn award(ctx: &Ctx<'_>, commander: Commander, req: Cs21702) -> Option<Sc21703> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut snapshot = match &doc.island {
            Some(saved) => Sc21201::decode(saved.snapshot.as_slice()).map_err(|_| ())?,
            None => crate::island::snapshot::initial(commander.0, ctx.gamedata),
        };
        let day = day_end(ctx.clock.unix_seconds(), &doc.region);
        refresh(&mut snapshot, &mut doc.island_feedback_day, day);
        let fallback = IslandConfig::default();
        let config = ctx.gamedata.map_or(&fallback, |data| &data.island);
        let drops = claim(&mut snapshot, config, &req).ok_or(())?;
        let saved = crate::island::snapshot::IslandState {
            snapshot: snapshot.encode_to_vec(),
        };
        if !saved.valid(commander.0) {
            return Err(());
        }
        doc.island = Some(saved);
        Ok(drops)
    })?;
    Some(match result {
        Ok(drop_list) => Sc21703 {
            result: 0,
            drop_list,
        },
        Err(_) => Sc21703 {
            result: 1,
            drop_list: vec![],
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn island_greeting_award_and_daily_reset() {
        let mut snapshot = crate::island::snapshot::initial(1, None);
        let req = Cs21702 {
            npc_id: 7,
            action_feedback_id: 101,
            ship_id: 0,
        };
        let config = IslandConfig::default();
        let mut day = 0;
        refresh(&mut snapshot, &mut day, 10);
        assert_eq!(
            claim(&mut snapshot, &config, &req).unwrap()[0].number,
            REWARD_AMOUNT
        );
        assert!(claim(&mut snapshot, &config, &req).is_none());
        refresh(&mut snapshot, &mut day, 20);
        assert!(claim(&mut snapshot, &config, &req).is_some());
        assert_eq!(
            snapshot.island.private_data.unwrap().item_list[0].num,
            2 * REWARD_AMOUNT
        );
    }
}
