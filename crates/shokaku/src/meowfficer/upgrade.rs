use crate::{
    inventory::ledger::{Cost, DropKind, Inventory},
    network::router::{Commander, Ctx},
    player::{
        document::{Meowfficer, MeowfficerState, PlayerDocument},
        gamedata::{CommanderAbilityTemplate, GameData},
    },
    proto::{Cs25008, Cs25010, Sc25001, Sc25009, Sc25011},
    wire::WireMessage,
};
use prost::Message;
use std::collections::BTreeSet;

pub(crate) const MAX_LEVEL: u32 = 30;
const MAX_MATERIALS: usize = 10;
const OFFER_COUNT: usize = 4;
const MAX_UPGRADE_OFFERS: usize = 2;
const EXP_SHARE: f64 = 7000.0;
const RATE_SCALE: f64 = 10000.0;
const SAME_GROUP_RATE: f64 = 1.2;
const SAME_GROUP_SKILL_EXP: u32 = 1;
const ABILITIES: &[u32] = &[
    101, 111, 121, 131, 141, 151, 161, 201, 211, 221, 301, 311, 321, 401, 411, 501, 511, 601, 611,
    621, 631, 641, 651, 701, 711, 721, 731, 741, 751, 761, 771, 801, 811, 821, 831, 901, 911, 921,
    931,
];
const LEVEL_EXP_3: [u32; 30] = [
    100, 200, 300, 400, 500, 600, 800, 1100, 1500, 2000, 2600, 3400, 4400, 5600, 7000, 8600, 10500,
    12700, 15200, 18000, 21100, 24600, 28500, 32800, 37500, 42600, 48300, 54600, 61500, 0,
];
const LEVEL_EXP_4: [u32; 30] = [
    100, 200, 300, 400, 600, 900, 1300, 1800, 2400, 3200, 4200, 5400, 6800, 8400, 10300, 12500,
    15000, 17800, 20900, 24400, 28300, 32600, 37300, 42600, 48500, 55000, 62100, 70000, 78700, 0,
];
const LEVEL_EXP_5: [u32; 30] = [
    100, 200, 400, 700, 1100, 1600, 2300, 3200, 4300, 5600, 7100, 8900, 11000, 13400, 16100, 19100,
    22500, 26300, 30500, 35100, 40100, 45700, 51900, 58700, 66100, 74100, 82900, 92500, 102900, 0,
];

fn level_exp(level: u32, rarity: u32) -> u32 {
    let index = level.saturating_sub(1) as usize;
    match rarity {
        3 => LEVEL_EXP_3.get(index).copied().unwrap_or(0),
        4 => LEVEL_EXP_4.get(index).copied().unwrap_or(0),
        _ => LEVEL_EXP_5.get(index).copied().unwrap_or(0),
    }
}

fn template_exp(rarity: u32) -> u32 {
    match rarity {
        3 => 200,
        4 => 300,
        _ => 500,
    }
}

fn template_cost(rarity: u32) -> u32 {
    match rarity {
        3 => 10,
        4 => 20,
        _ => 30,
    }
}

pub(crate) fn add_exp(cat: &Meowfficer, rarity: u32, gained: u32) -> (u32, u32) {
    let mut level = cat.level.clamp(1, MAX_LEVEL);
    let mut exp = cat.exp;
    if level == MAX_LEVEL {
        return (level, exp);
    }
    exp = exp.saturating_add(gained);
    while level < MAX_LEVEL {
        let need = level_exp(level, rarity);
        if need == 0 || exp < need {
            break;
        }
        exp -= need;
        level += 1;
    }
    (level, exp)
}

fn add_skill_exp(
    cat: &mut Meowfficer,
    gained: u32,
    mut template: impl FnMut(u32) -> Option<(u32, u32)>,
) {
    let Some(skill) = cat.skill.first_mut() else {
        return;
    };
    let mut exp = skill.exp.saturating_add(gained);
    while let Some((need, next_id)) = template(skill.id) {
        if next_id == 0 || next_id == skill.id || exp < need {
            break;
        }
        exp -= need;
        skill.id = next_id;
    }
    skill.exp = exp;
}

fn base_state(ctx: &Ctx<'_>) -> Option<MeowfficerState> {
    Some(crate::meowfficer::build::initial_state(
        Sc25001::decode(ctx.snapshot?.payload(25001)?).ok()?,
    ))
}

fn feeds_forbidden(state: &MeowfficerState, fleets: &[Vec<u8>], id: u32) -> bool {
    state
        .home
        .as_ref()
        .is_some_and(|home| home.slots.iter().any(|slot| slot.commander_id == id))
        || fleets.iter().any(|raw| {
            WireMessage::parse(raw).is_some_and(|wire| {
                wire.repeated(4).any(|field| {
                    field
                        .as_bytes()
                        .and_then(WireMessage::parse)
                        .and_then(|info| info.last_varint(2))
                        == Some(u64::from(id))
                })
            })
        })
}

fn feed_fleets<'a>(
    doc: &'a PlayerDocument,
    snapshot: Option<&'a [Vec<u8>]>,
) -> Option<&'a [Vec<u8>]> {
    doc.fleet_groups.as_deref().or(snapshot)
}

fn consume_material(state: &mut MeowfficerState, id: u32) {
    state.commanders.remove(&id);
    for preset in &mut state.presets {
        for slot in &mut preset.commander_ids {
            if *slot == id {
                *slot = 0;
            }
        }
    }
}

fn material_exp<'a>(
    material: &Meowfficer,
    rarity: u32,
    same_group: bool,
    ability: impl Fn(u32) -> Option<&'a CommanderAbilityTemplate>,
) -> f64 {
    let mut fixed = 0.0;
    let mut ratio = 0.0;
    for effect in material
        .ability
        .iter()
        .filter_map(|&id| ability(id))
        .flat_map(|a| &a.add)
    {
        if effect[3].as_u64() == Some(202) {
            let amount = effect[4].as_f64().unwrap_or(0.0);
            match effect[0].as_u64() {
                Some(1) => fixed += amount,
                Some(2) => ratio += amount,
                _ => {}
            }
        }
    }
    let earned: f64 = (1..material.level)
        .map(|level| f64::from(level_exp(level, rarity)))
        .sum();
    let base = f64::from(template_exp(rarity))
        + (earned + f64::from(material.exp)) * EXP_SHARE / RATE_SCALE;
    base * if same_group { SAME_GROUP_RATE } else { 1.0 } * (1.0 + ratio / RATE_SCALE) + fixed
}

fn candidate_choices(
    cat: &Meowfficer,
    data: Option<&crate::player::gamedata::GameData>,
    mut roll: impl FnMut(usize) -> usize,
) -> Vec<u32> {
    if let Some(data) = data
        && let Some(template) = data.commander_talent_template(cat.template_id)
    {
        if template.ability_refresh_type == 1 {
            let index = cat.ability_origin.len() + cat.used_pt as usize;
            if let Some(&id) = template.ability_show.get(index) {
                return vec![id];
            }
            return template
                .ability_show
                .iter()
                .copied()
                .find(|id| {
                    let Some(offer) = data.commander_ability(*id) else {
                        return false;
                    };
                    !cat.ability.iter().any(|learned| {
                        data.commander_ability(*learned).is_some_and(|learned| {
                            learned.group_id == offer.group_id && learned.worth >= offer.worth
                        })
                    })
                })
                .into_iter()
                .collect();
        }
        let fixed_only: BTreeSet<u32> = data
            .commander_templates()
            .filter_map(|cat| data.commander_talent_template(cat.id))
            .filter(|cat| cat.ability_refresh_type == 1)
            .flat_map(|cat| cat.ability_show.iter().copied())
            .collect();
        let groups: BTreeSet<u32> = cat
            .ability
            .iter()
            .filter_map(|id| data.commander_ability(*id).map(|a| a.group_id))
            .collect();
        let mut upgrades: Vec<u32> = cat
            .ability
            .iter()
            .filter_map(|id| data.commander_ability(*id).map(|ability| ability.next))
            .filter(|id| *id != 0)
            .filter(|id| {
                data.commander_ability(*id).is_some_and(|ability| {
                    !fixed_only.contains(id) && ability_allowed(ability, template.nationality)
                })
            })
            .collect();
        upgrades.sort_unstable();
        upgrades.dedup();
        shuffle(&mut upgrades, &mut roll);
        let mut choices: Vec<u32> = upgrades.into_iter().take(MAX_UPGRADE_OFFERS).collect();
        let mut fresh: Vec<u32> = data
            .commander_ability_groups()
            .filter_map(|group| group.ability_list.first().copied())
            .filter(|id| !fixed_only.contains(id))
            .filter(|id| {
                data.commander_ability(*id).is_some_and(|ability| {
                    ability.worth == 1
                        && !groups.contains(&ability.group_id)
                        && ability_allowed(ability, template.nationality)
                })
            })
            .collect();
        fresh.sort_unstable();
        fresh.dedup();
        shuffle(&mut fresh, &mut roll);
        for id in fresh {
            if choices.len() >= OFFER_COUNT {
                break;
            }
            choices.push(id);
        }
        return choices;
    }
    let groups: BTreeSet<u32> = cat.ability.iter().map(|id| id / 10).collect();
    let mut upgrades: Vec<u32> = cat
        .ability
        .iter()
        .filter_map(|id| {
            let next = id.checked_add(1)?;
            (next % 10 <= 3 && next % 10 != 0).then_some(next)
        })
        .collect();
    upgrades.sort_unstable();
    upgrades.dedup();
    shuffle(&mut upgrades, &mut roll);
    let mut choices: Vec<u32> = upgrades.into_iter().take(MAX_UPGRADE_OFFERS).collect();
    let mut fresh: Vec<u32> = ABILITIES
        .iter()
        .copied()
        .filter(|id| {
            !groups.contains(&(id / 10)) && !choices.iter().any(|choice| choice / 10 == id / 10)
        })
        .collect();
    shuffle(&mut fresh, &mut roll);
    for id in fresh {
        if choices.len() >= OFFER_COUNT {
            break;
        }
        choices.push(id);
    }
    choices
}

fn ability_allowed(
    ability: &crate::player::gamedata::CommanderAbilityTemplate,
    nationality: u32,
) -> bool {
    ability.add.iter().all(|entry| {
        let Some(fields) = entry.as_array() else {
            return true;
        };
        let Some(nations) = fields.get(1).and_then(serde_json::Value::as_array) else {
            return true;
        };
        nations.is_empty()
            || nations
                .iter()
                .any(|id| id.as_u64() == Some(u64::from(nationality)))
    })
}

fn shuffle(values: &mut [u32], roll: &mut impl FnMut(usize) -> usize) {
    for index in (1..values.len()).rev() {
        values.swap(index, roll(index + 1));
    }
}

fn random_index(limit: usize) -> usize {
    let mut bytes = [0; 4];
    if getrandom::fill(&mut bytes).is_err() {
        return 0;
    }
    (u32::from_le_bytes(bytes) as usize) % limit
}

pub fn feed_route(ctx: &Ctx<'_>, commander: Commander, request: Cs25008) -> Option<Sc25009> {
    let snapshot = ctx.snapshot?;
    let base = base_state(ctx)?;
    let inventory = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    let login_fleets = snapshot.fleet_groups();
    let now = ctx.clock.unix_seconds();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc.meowfficer.clone().unwrap_or(base);
        let fleets = feed_fleets(doc, login_fleets.as_deref()).ok_or(())?;
        let data = ctx.gamedata.ok_or(())?;
        let templates: Vec<_> = data.commander_templates().cloned().collect();
        crate::meowfficer::placement::settle(&mut state, &templates, now);
        let target = state.commanders.get(&request.targetid).cloned().ok_or(())?;
        let target_template = data
            .commander_templates()
            .find(|t| t.id == target.template_id)
            .ok_or(())?;
        if request.materialid.is_empty()
            || request.materialid.len() > MAX_MATERIALS
            || (target.level >= MAX_LEVEL
                && target.skill.first().is_none_or(|skill| skill.id % 10 == 3))
        {
            return Err(());
        }
        let mut seen = BTreeSet::new();
        let mut exp_gain = 0.0f64;
        let mut skill_gain = 0u32;
        let mut gold_cost = 0.0f64;
        for id in &request.materialid {
            if *id == request.targetid || !seen.insert(*id) || feeds_forbidden(&state, fleets, *id)
            {
                return Err(());
            }
            let material = state.commanders.get(id).ok_or(())?;
            if material.is_locked != 0 {
                return Err(());
            }
            let template = data
                .commander_templates()
                .find(|t| t.id == material.template_id)
                .ok_or(())?;
            let same = material.template_id / 10 == target.template_id / 10;
            exp_gain += material_exp(material, template.rarity, same, |id| {
                data.commander_ability(id)
            });
            if same {
                skill_gain = skill_gain.saturating_add(SAME_GROUP_SKILL_EXP);
            }
            let unit = f64::from(template_cost(template.rarity));
            gold_cost += unit
                + unit
                    * f64::from(material.level.saturating_sub(1))
                    * (0.85 + 0.15 * f64::from(material.level));
        }
        let ledger = doc.inventory.clone().unwrap_or_default();
        let ledger = inventory
            .spend(
                &ledger,
                &[Cost {
                    kind: DropKind::Resource,
                    id: 1,
                    count: gold_cost.floor() as u64,
                }],
            )
            .map_err(|_| ())?;
        let earned = exp_gain.floor().clamp(0.0, u32::MAX as f64) as u32;
        let (level, exp) = add_exp(&target, target_template.rarity, earned);
        let target = state.commanders.get_mut(&request.targetid).ok_or(())?;
        target.level = level;
        target.exp = exp;
        add_skill_exp(target, skill_gain, |id| {
            data.commander_skill(id).map(|row| (row.exp, row.next_id))
        });
        for &id in &request.materialid {
            consume_material(&mut state, id);
        }
        doc.meowfficer = Some(state);
        doc.inventory = Some(ledger);
        Ok::<_, ()>(())
    })?;
    Some(Sc25009 {
        result: u32::from(result.is_err()),
    })
}

pub fn talent_route(ctx: &Ctx<'_>, commander: Commander, request: Cs25010) -> Option<Sc25011> {
    let base = base_state(ctx)?;
    let templates: Vec<_> = ctx
        .gamedata
        .into_iter()
        .flat_map(GameData::commander_templates)
        .cloned()
        .collect();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc.meowfficer.clone().unwrap_or(base);
        crate::meowfficer::placement::settle(&mut state, &templates, ctx.clock.unix_seconds());
        let cat = state.commanders.get_mut(&request.commanderid).ok_or(())?;
        let total = cat.level / 5;
        if total <= cat.used_pt {
            return Err(());
        }
        if cat.talent_choices.is_empty() {
            cat.talent_choices = candidate_choices(cat, ctx.gamedata, random_index);
        }
        if cat.talent_choices.is_empty() {
            return Err(());
        }
        let choices = cat.talent_choices.clone();
        doc.meowfficer = Some(state);
        Ok::<_, ()>(choices)
    })?;
    Some(match result {
        Ok(abilityid) => Sc25011 {
            result: 0,
            abilityid,
        },
        Err(_) => Sc25011 {
            result: 1,
            abilityid: Vec::new(),
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn material_exp_applies_fixed_after_ratios_and_rounds_the_total_once() {
        let ability: CommanderAbilityTemplate = serde_json::from_value(serde_json::json!({
            "id": 5071, "group_id": 507, "worth": 1, "next": 0,
            "add": [[2, [], [], 202, 1000], [1, [], [], 202, 5], [2, [], [], 201, 1000]]
        }))
        .unwrap();
        let cat = Meowfficer {
            level: 1,
            exp: 1,
            ability: vec![5071],
            ..Default::default()
        };
        let exp = material_exp(&cat, 3, true, |id| (id == 5071).then_some(&ability));
        assert_eq!(exp.floor() as u32, 269);
        assert_eq!((exp + exp).floor() as u32, 539);
        let level_seven = Meowfficer {
            level: 7,
            exp: 470,
            ..Default::default()
        };
        assert_eq!(
            material_exp(&level_seven, 3, false, |_| None).floor() as u32,
            1999
        );
    }

    #[test]
    fn current_fleet_overrides_login_and_consumption_clears_only_matching_preset_slots() {
        use crate::player::document::MeowfficerPreset;
        let mut state = MeowfficerState {
            presets: vec![MeowfficerPreset {
                id: 1,
                commander_ids: vec![7, 8],
                ..Default::default()
            }],
            ..Default::default()
        };
        state.commanders.insert(7, Meowfficer::default());
        let login = vec![vec![8, 1, 34, 4, 8, 1, 16, 7]];
        let mut doc = PlayerDocument::default();
        assert!(feeds_forbidden(
            &state,
            feed_fleets(&doc, Some(&login)).unwrap(),
            7
        ));
        doc.fleet_groups = Some(vec![vec![8, 1, 34, 4, 8, 2, 16, 8]]);
        let fleets = feed_fleets(&doc, Some(&login)).unwrap();
        assert!(!feeds_forbidden(&state, fleets, 7));
        assert!(feeds_forbidden(&state, fleets, 8));
        consume_material(&mut state, 7);
        assert!(!state.commanders.contains_key(&7));
        assert_eq!(state.presets[0].commander_ids, [0, 8]);
    }

    #[test]
    fn feeding_exp_respects_rarity_caps_and_skill_exp() {
        let cat = Meowfficer {
            level: 1,
            exp: 90,
            ..Default::default()
        };
        assert_eq!(add_exp(&cat, 3, 20), (2, 10));
        let mut cat = Meowfficer {
            skill: vec![crate::player::document::MeowfficerSkill {
                id: 10011,
                exp: 0,
                level: 0,
            }],
            ..Default::default()
        };
        add_skill_exp(&mut cat, 1, |id| match id {
            10011 => Some((1, 10012)),
            10012 => Some((3, 10013)),
            _ => None,
        });
        assert_eq!((cat.skill[0].id, cat.skill[0].exp), (10012, 0));
    }

    #[test]
    fn talent_choices_are_stable_and_include_upgrades_and_new_groups() {
        let cat = Meowfficer {
            ability: vec![101],
            ..Default::default()
        };
        let choices = candidate_choices(&cat, None, |_| 0);
        assert!(choices.contains(&102));
        assert!(choices.iter().any(|id| *id / 10 != 10));
        assert_eq!(choices, candidate_choices(&cat, None, |_| 0));
    }

    #[test]
    fn level_exp_matches_commander_level_rarity_rows() {
        assert_eq!(level_exp(1, 3), 100);
        assert_eq!(level_exp(1, 5), 100);
        assert_eq!(level_exp(30, 5), 0);
    }
}
