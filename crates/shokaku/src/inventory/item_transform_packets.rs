use std::collections::BTreeMap;

use prost::Message;
use serde_json::Value;

use crate::{
    inventory::ledger::{Cost, Drop, DropKind, Inventory},
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{Cs14015, Cs15002, Cs15004, Dropinfo, Sc14001, Sc14016, Sc15003, Sc25001},
};

const INVALID: u32 = 1;
const DROP_RESOURCE: u32 = 1;
const DROP_ITEM: u32 = 2;
const DROP_EQUIPMENT: u32 = 3;

pub struct TransformEquipment;
impl Packet for TransformEquipment {
    const REQUEST: u16 = 14015;
    const RESPONSE: u16 = 14016;
    type Request = Cs14015;
    type Response = Sc14016;
}

pub struct UseItem;
impl Packet for UseItem {
    const REQUEST: u16 = 15002;
    const RESPONSE: u16 = 15003;
    type Request = Cs15002;
    type Response = Sc15003;
}

pub struct UseItemNotice;
impl Packet for UseItemNotice {
    const REQUEST: u16 = 15004;
    const RESPONSE: u16 = 0;
    type Request = Cs15004;
    type Response = Empty;
}

#[derive(Clone, PartialEq, Message)]
pub struct Empty {}

fn number(value: &Value, key: &str) -> Option<u32> {
    u32::try_from(value.get(key)?.as_u64()?).ok()
}

fn pairs(value: &Value) -> Option<Vec<(u32, u32)>> {
    if value.is_null() {
        return Some(Vec::new());
    }
    value
        .as_array()?
        .iter()
        .map(|entry| {
            let values = entry.as_array()?;
            Some((
                u32::try_from(values.first()?.as_u64()?).ok()?,
                u32::try_from(values.get(1)?.as_u64()?).ok()?,
            ))
        })
        .collect()
}

fn total(values: &[(u32, u32)]) -> Vec<Cost> {
    values
        .iter()
        .map(|(id, count)| Cost {
            kind: DropKind::Item,
            id: *id,
            count: u64::from(*count),
        })
        .collect()
}

fn transformed_counts(
    baseline: &[u8],
    doc: &crate::player::document::PlayerDocument,
    source: u32,
    target: u32,
) -> Option<[(u32, u32); 2]> {
    let projected = crate::login::projection::equipment(baseline, doc)?;
    let bag = crate::proto::Sc14001::decode(projected.as_slice()).ok()?;
    let count = |id| {
        bag.equip_list
            .iter()
            .find(|row| row.id == id)
            .map_or(0, |row| row.count)
    };
    Some([
        (source, count(source).checked_sub(1)?),
        (target, count(target).checked_add(1)?),
    ])
}

#[cfg(test)]
#[test]
fn equipment_transform_preserves_baseline_and_saved_counts() {
    use crate::proto::{Equipinfo, Sc14001};
    let baseline = Sc14001 {
        equip_list: vec![
            Equipinfo { id: 100, count: 3 },
            Equipinfo { id: 200, count: 2 },
        ],
        ..Default::default()
    }
    .encode_to_vec();
    let mut doc = crate::player::document::PlayerDocument::default();
    assert_eq!(
        transformed_counts(&baseline, &doc, 100, 200),
        Some([(100, 2), (200, 3)])
    );
    doc.equipment_inventory_deltas.extend([(100, -1), (200, 2)]);
    assert_eq!(
        transformed_counts(&baseline, &doc, 100, 200),
        Some([(100, 1), (200, 5)])
    );
    doc.equipment
        .get_or_insert_with(Default::default)
        .counts
        .extend([(100, 1), (200, 0)]);
    assert_eq!(
        transformed_counts(&baseline, &doc, 100, 200),
        Some([(100, 0), (200, 1)])
    );
}

pub fn transform_equipment(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: Cs14015,
) -> Option<Sc14016> {
    let snapshot = ctx.snapshot?;
    let inventory = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    let formulas = ctx.gamedata?.world_table("equip_upgrade_data")?;
    let templates = &ctx.gamedata?.equipment_templates;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let formula = formulas.get(&request.upgrade_id).ok_or(())?;
        let root = number(formula, "upgrade_from").ok_or(())?;
        let target = number(formula, "target_id").ok_or(())?;
        if request.equip_id == 0 || target == 0 || request.equip_id == target {
            return Err(());
        }
        let mut current_root = request.equip_id;
        for _ in 0..32 {
            let row = templates.get(&current_root).ok_or(())?;
            let prev = number(row, "prev").unwrap_or(0);
            if prev == 0 {
                break;
            }
            current_root = prev;
        }
        if current_root != root || !templates.contains_key(&target) {
            return Err(());
        }
        let mut equipment = doc.equipment.clone().unwrap_or_default();
        let baseline = snapshot.payload(14001).ok_or(())?;
        let counts = transformed_counts(baseline, doc, request.equip_id, target).ok_or(())?;
        let coin = u64::from(number(formula, "coin_consume").unwrap_or(0));
        let mut costs = Vec::new();
        if coin > 0 {
            costs.push(Cost {
                kind: DropKind::Resource,
                id: 1,
                count: coin,
            });
        }
        costs.extend(total(
            &pairs(formula.get("material_consume").unwrap_or(&Value::Null)).ok_or(())?,
        ));
        let mut ledger = inventory
            .spend(&doc.inventory.clone().unwrap_or_default(), &costs)
            .map_err(|_| ())?;
        let mut returns = Vec::<Drop>::new();
        let mut at = request.equip_id;
        for _ in 0..32 {
            let row = templates.get(&at).ok_or(())?;
            let prev = number(row, "prev").unwrap_or(0);
            if prev == 0 {
                break;
            }
            let previous = templates.get(&prev).ok_or(())?;
            if let Some(items) = previous.get("trans_use_item") {
                for (id, amount) in pairs(items).ok_or(())? {
                    returns.push(Drop {
                        kind: DropKind::Item,
                        id,
                        count: u64::from(amount),
                    });
                }
            }
            at = prev;
        }
        let destroy_gold = u64::from(
            number(templates.get(&request.equip_id).ok_or(())?, "destory_gold").unwrap_or(0),
        );
        if destroy_gold > 0 {
            returns.push(Drop {
                kind: DropKind::Resource,
                id: 1,
                count: destroy_gold,
            });
        }
        ledger = inventory.grant(&ledger, &returns).map_err(|_| ())?;
        equipment.counts.extend(counts);
        if !equipment.valid() {
            return Err(());
        }
        doc.equipment = Some(equipment);
        doc.inventory = Some(ledger);
        Ok::<(), ()>(())
    });
    Some(Sc14016 {
        result: u32::from(!result.is_some_and(|r| r.is_ok())),
    })
}

fn parse_choices(value: &Value) -> Vec<(u32, u32, u32)> {
    let mut choices = Vec::new();
    let Some(entries) = value.as_array() else {
        return choices;
    };
    for entry in entries {
        let Some(values) = entry.as_array() else {
            continue;
        };
        if values.len() < 3 {
            continue;
        }
        let (Some(kind), Some(id), Some(count)) =
            (values[0].as_u64(), values[1].as_u64(), values[2].as_u64())
        else {
            continue;
        };
        let (Ok(kind), Ok(id), Ok(count)) =
            (u32::try_from(kind), u32::try_from(id), u32::try_from(count))
        else {
            continue;
        };
        choices.push((kind, id, count));
    }
    choices
}

fn random_index(len: usize, draw: impl FnOnce(usize) -> usize) -> Option<usize> {
    (len > 0).then(|| draw(len) % len)
}

fn tech_pack_tiers(id: u32) -> Option<(usize, &'static [(usize, u32)])> {
    if !(30011..=30045).contains(&id) {
        return None;
    }
    let nation = ((id / 10) % 10 - 1) as usize;
    let tiers: &[(usize, u32)] = match id % 10 {
        1 => &[(0, 100)],
        2 => &[(0, 60), (1, 40)],
        3 => &[(1, 75), (2, 25)],
        4 => &[(2, 85), (3, 15)],
        5 => &[(3, 100)],
        _ => return None,
    };
    Some((nation, tiers))
}

fn open_tech_pack(
    ctx: &Ctx<'_>,
    doc: &mut crate::player::document::PlayerDocument,
    inventory: &Inventory,
    cost: Cost,
) -> Result<Vec<Dropinfo>, ()> {
    let (nation, tiers) = tech_pack_tiers(cost.id).ok_or(())?;
    let templates = &ctx.gamedata.ok_or(())?.equipment_templates;
    let pools: [[Vec<u32>; 4]; 4] =
        serde_json::from_str(include_str!("tech_pack_pools.json")).map_err(|_| ())?;
    let pools = tiers
        .iter()
        .map(|&(tier, weight)| {
            let candidates = pools[nation][tier]
                .iter()
                .copied()
                .filter(|id| templates.contains_key(id))
                .collect::<Vec<_>>();
            (!candidates.is_empty())
                .then_some((weight, candidates))
                .ok_or(())
        })
        .collect::<Result<Vec<_>, _>>()?;

    let snapshot = ctx.snapshot.ok_or(())?;
    let baseline = snapshot.payload(14001).ok_or(())?;
    let projected = crate::login::projection::equipment(baseline, doc).ok_or(())?;
    let bag = Sc14001::decode(projected.as_slice()).map_err(|_| ())?;
    let mut counts: BTreeMap<_, _> = bag
        .equip_list
        .into_iter()
        .map(|item| (item.id, item.count))
        .collect();
    let used = counts.values().map(|&count| u64::from(count)).sum::<u64>();
    if snapshot.equipment_capacity().is_some_and(|capacity| {
        capacity > 0 && used.saturating_add(cost.count) > u64::from(capacity)
    }) {
        return Err(());
    }
    let ledger = inventory
        .spend(
            &doc.inventory.clone().unwrap_or_default(),
            std::slice::from_ref(&cost),
        )
        .map_err(|_| ())?;

    let mut seed = ctx.clock.unix_seconds().wrapping_add(cost.id);
    let mut draw = |range: u32| {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 8) % range
    };
    let mut drops = BTreeMap::<u32, u32>::new();
    for _ in 0..cost.count {
        let mut roll = draw(100);
        let (_, candidates) = pools
            .iter()
            .find(|(weight, _)| {
                if roll < *weight {
                    true
                } else {
                    roll -= *weight;
                    false
                }
            })
            .ok_or(())?;
        let id = candidates[draw(candidates.len() as u32) as usize];
        let count = counts.entry(id).or_default();
        *count = count.checked_add(1).ok_or(())?;
        *drops.entry(id).or_default() += 1;
    }
    let equip = doc.equipment.get_or_insert_with(Default::default);
    equip
        .counts
        .extend(drops.keys().map(|&id| (id, counts[&id])));
    doc.inventory = Some(ledger);
    Ok(drops
        .into_iter()
        .map(|(id, number)| Dropinfo {
            r#type: DROP_EQUIPMENT,
            id,
            number,
        })
        .collect())
}

pub fn use_item(ctx: &Ctx<'_>, commander: Commander, request: Cs15002) -> Option<Sc15003> {
    let snapshot = ctx.snapshot?;
    let inventory = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    let mut drops = Vec::<Dropinfo>::new();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        if request.count == 0 {
            return Err(());
        }
        let item = ctx.gamedata.ok_or(())?.item(request.id).ok_or(())?;
        let usage = item.usage.as_deref().ok_or(())?;
        let cost = Cost {
            kind: DropKind::Item,
            id: request.id,
            count: u64::from(request.count),
        };
        if usage == "usage_drop" && tech_pack_tiers(request.id).is_some() {
            if !request.arg.is_empty() {
                return Err(());
            }
            drops = open_tech_pack(ctx, doc, &inventory, cost)?;
            return Ok(());
        }
        if matches!(usage, "usage_skin_discount" | "usage_shop_discount") {
            let [shop_id] = request.arg.as_slice() else {
                return Err(());
            };
            if request.count != 1 {
                return Err(());
            }
            let discount = crate::shop::skin_coupon::voucher_discount(
                item.usage_arg.as_ref().ok_or(())?,
                usage,
                *shop_id,
            )
            .ok_or(())?;
            drops.push(crate::shop::skin_coupon::buy_discounted(
                ctx,
                doc,
                &inventory,
                *shop_id,
                discount,
                Some(cost),
            )?);
            return Ok(());
        }
        if usage == "usage_drop_random_skin" {
            if !request.arg.is_empty() {
                return Err(());
            }
            let extras = item
                .display_icon
                .as_ref()
                .map(parse_choices)
                .unwrap_or_default();
            drops = crate::shop::skin_coupon::open_pack(
                ctx,
                doc,
                &inventory,
                cost,
                item.usage_arg.as_ref().ok_or(())?,
                &extras,
            )?;
            return Ok(());
        }
        if usage == "usage_reduce_commander_time" {
            let [box_id] = request.arg.as_slice() else {
                return Err(());
            };
            let seconds =
                crate::player::gamedata::list_entry(item.usage_arg.as_ref().ok_or(())?, 0)
                    .and_then(Value::as_u64)
                    .and_then(|n| u32::try_from(n).ok())
                    .filter(|&n| n != 0)
                    .ok_or(())?;
            let mut state = match &doc.meowfficer {
                Some(state) => state.clone(),
                None => crate::meowfficer::build::initial_state(
                    Sc25001::decode(snapshot.payload(25001).ok_or(())?).map_err(|_| ())?,
                ),
            };
            let ledger = crate::meowfficer::quick::accelerate_box(
                &mut state,
                &inventory,
                &doc.inventory.clone().unwrap_or_default(),
                cost,
                *box_id,
                ctx.clock.unix_seconds(),
                seconds,
            )?;
            doc.meowfficer = Some(state);
            doc.inventory = Some(ledger);
            return Ok(());
        }
        if usage == "usage_dorm_lv_up" {
            if request.count != 1 {
                return Err(());
            }
            let ledger = inventory
                .spend(&doc.inventory.clone().unwrap_or_default(), &[cost])
                .map_err(|_| ())?;
            crate::backyard::dorm_state::expand_area(ctx, doc).ok_or(())?;
            doc.inventory = Some(ledger);
            return Ok(());
        }
        if usage == "usage_food" {
            let amount = crate::player::gamedata::list_entry(item.usage_arg.as_ref().ok_or(())?, 0)
                .and_then(Value::as_u64)
                .ok_or(())? as u32;
            let ledger = inventory
                .spend(&doc.inventory.clone().unwrap_or_default(), &[cost])
                .map_err(|_| ())?;
            crate::backyard::dorm_state::add_food(ctx, doc, amount.saturating_mul(request.count))
                .ok_or(())?;
            doc.inventory = Some(ledger);
            return Ok(());
        }
        let mut multiply_count = true;
        let selected = match usage {
            "usage_drop_appointed" => {
                let choices = item
                    .usage_arg
                    .as_ref()
                    .map(parse_choices)
                    .unwrap_or_default();
                if request.arg.len() < 3
                    || !choices.contains(&(request.arg[0], request.arg[1], request.arg[2]))
                {
                    return Err(());
                }
                vec![(request.arg[0], request.arg[1], request.arg[2])]
            }
            "usage_drop" | "usgae_drop_template" | "usage_drop_template" | "usage_invitation" => {
                let values = item
                    .display_icon
                    .as_ref()
                    .map(parse_choices)
                    .unwrap_or_default();
                if values.is_empty() {
                    return Err(());
                }
                if usage == "usage_invitation" {
                    let id = *request.arg.first().ok_or(())?;
                    let candidate = values
                        .iter()
                        .find(|(_, choice, _)| *choice == id)
                        .copied()
                        .ok_or(())?;
                    vec![candidate]
                } else {
                    let mut seed = ctx.clock.unix_seconds().wrapping_add(request.id);
                    let mut selected = Vec::with_capacity(request.count as usize);
                    for _ in 0..request.count {
                        let index = random_index(values.len(), |_| {
                            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                            seed as usize
                        })
                        .ok_or(())?;
                        selected.push(values[index]);
                    }
                    multiply_count = false;
                    selected
                }
            }
            _ => return Err(()),
        };
        let mut gains = Vec::new();
        for (kind, id, count) in selected {
            let amount = if multiply_count {
                u64::from(count)
                    .checked_mul(u64::from(request.count))
                    .ok_or(())?
            } else {
                u64::from(count)
            };
            let drop_kind = match kind {
                DROP_RESOURCE => DropKind::Resource,
                DROP_ITEM => DropKind::Item,
                _ => return Err(()),
            };
            drops.push(Dropinfo {
                r#type: kind,
                id,
                number: u32::try_from(amount).map_err(|_| ())?,
            });
            gains.push(Drop {
                kind: drop_kind,
                id,
                count: amount,
            });
        }
        let mut ledger = inventory
            .spend(&doc.inventory.clone().unwrap_or_default(), &[cost])
            .map_err(|_| ())?;
        ledger = inventory.grant(&ledger, &gains).map_err(|_| ())?;
        doc.inventory = Some(ledger);
        Ok::<(), ()>(())
    });
    let success = result.is_some_and(|value| value.is_ok());
    let drop_list = if success { drops } else { Vec::new() };
    Some(Sc15003 {
        result: if success { 0 } else { INVALID },
        drop_list,
    })
}

pub fn use_item_notice(_ctx: &Ctx<'_>, _commander: Commander, _request: Option<Cs15004>) {}
