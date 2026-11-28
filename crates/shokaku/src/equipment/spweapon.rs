use std::collections::{BTreeMap, BTreeSet};

use prost::Message;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
    inventory::ledger::{Cost, DropKind, Inventory},
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{
        Cs14201, Cs14203, Cs14205, Cs14207, Cs14209, Sc12001, Sc12010, Sc14001, Sc14202, Sc14204,
        Sc14206, Sc14208, Sc14210, Spweaponinfo,
    },
};

const MAX_SPWEAPONS: usize = 4096;
const CONFIRM_EXCHANGE: u32 = 1;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpWeaponState {
    pub weapons: BTreeMap<u32, Vec<u8>>,
    pub owners: BTreeMap<u32, u32>,
}

impl SpWeaponState {
    pub fn valid(&self) -> bool {
        self.weapons.len() <= MAX_SPWEAPONS
            && self.weapons.iter().all(|(id, bytes)| {
                *id != 0
                    && Spweaponinfo::decode(bytes.as_slice())
                        .is_ok_and(|weapon| weapon.id == *id && weapon.template_id != 0)
            })
            && self.owners.len() <= self.weapons.len()
            && self.owners.keys().all(|id| self.weapons.contains_key(id))
    }
}

pub struct Equip;
impl Packet for Equip {
    const REQUEST: u16 = 14201;
    const RESPONSE: u16 = 14202;
    type Request = Cs14201;
    type Response = Sc14202;
}

pub struct Upgrade;
impl Packet for Upgrade {
    const REQUEST: u16 = 14203;
    const RESPONSE: u16 = 14204;
    type Request = Cs14203;
    type Response = Sc14204;
}

pub struct Reforge;
impl Packet for Reforge {
    const REQUEST: u16 = 14205;
    const RESPONSE: u16 = 14206;
    type Request = Cs14205;
    type Response = Sc14206;
}

pub struct ConfirmReforge;
impl Packet for ConfirmReforge {
    const REQUEST: u16 = 14207;
    const RESPONSE: u16 = 14208;
    type Request = Cs14207;
    type Response = Sc14208;
}

pub struct Craft;
impl Packet for Craft {
    const REQUEST: u16 = 14209;
    const RESPONSE: u16 = 14210;
    type Request = Cs14209;
    type Response = Sc14210;
}

fn rows<'a>(ctx: &'a Ctx<'_>, name: &str) -> Option<&'a BTreeMap<u32, Value>> {
    ctx.gamedata?.world_table(name)
}

fn number(row: &Value, field: &str) -> u32 {
    row.get(field).and_then(Value::as_u64).unwrap_or(0) as u32
}

fn list(row: &Value, field: &str) -> Vec<u32> {
    row.get(field)
        .and_then(Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(Value::as_u64)
                .map(|v| v as u32)
                .collect()
        })
        .unwrap_or_default()
}

fn pairs(row: &Value, field: &str) -> Vec<(u32, u32)> {
    row.get(field)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|pair| {
            let pair = pair.as_array()?;
            Some((
                u32::try_from(pair.first()?.as_u64()?).ok()?,
                u32::try_from(pair.get(1)?.as_u64()?).ok()?,
            ))
        })
        .collect()
}

fn rows_by_id(ctx: &Ctx<'_>, name: &str) -> Option<BTreeMap<u32, Value>> {
    let value = rows(ctx, name)?;
    Some(value.clone())
}

fn spweapon_stats(ctx: &Ctx<'_>) -> Option<BTreeMap<u32, Value>> {
    let source = rows(ctx, "spweapon_data_statistics")?;
    let mut result = source.clone();
    for (id, row) in source {
        let base = number(row, "base");
        if base == 0 {
            continue;
        }
        let Some(base_row) = source.get(&base) else {
            continue;
        };
        let mut merged = base_row.as_object()?.clone();
        merged.extend(row.as_object()?.clone());
        result.insert(*id, Value::Object(merged));
    }
    Some(result)
}

fn initial_state(
    ctx: &Ctx<'_>,
    doc: &crate::player::document::PlayerDocument,
) -> Option<SpWeaponState> {
    let snapshot = ctx.snapshot?;
    let mut state = SpWeaponState::default();
    let mut add_ship = |ship: crate::proto::Shipinfo| {
        if let Some(info) = ship.spweapon {
            state.owners.insert(info.id, ship.id);
            state.weapons.insert(info.id, info.encode_to_vec());
        }
    };
    for frame in snapshot.frames() {
        match frame.packet_id {
            12001 => {
                if let Ok(message) = Sc12001::decode(frame.payload.as_slice()) {
                    for ship in message.shiplist {
                        add_ship(ship);
                    }
                }
            }
            12010 => {
                if let Ok(message) = Sc12010::decode(frame.payload.as_slice()) {
                    for ship in message.ship_list {
                        add_ship(ship);
                    }
                }
            }
            _ => {}
        }
    }
    let equip = snapshot.payload(14001)?;
    for weapon in Sc14001::decode(equip).ok()?.spweapon_list {
        state.weapons.insert(weapon.id, weapon.encode_to_vec());
        state.owners.insert(weapon.id, 0);
    }
    if let Some(saved) = &doc.spweapons {
        state = saved.clone();
    }
    Some(state)
}

fn weapon(state: &SpWeaponState, id: u32, ship_id: u32) -> Option<Spweaponinfo> {
    let owner = state.owners.get(&id).copied().unwrap_or(0);
    if ship_id == 0 && owner != 0 || ship_id != 0 && owner != ship_id {
        return None;
    }
    Spweaponinfo::decode(state.weapons.get(&id)?.as_slice()).ok()
}

fn costs(
    inventory: &Inventory,
    ledger: &crate::inventory::ledger::Ledger,
    entries: &[(u32, u32)],
    gold: u32,
) -> Option<crate::inventory::ledger::Ledger> {
    let mut costs: Vec<Cost> = entries
        .iter()
        .map(|(id, count)| Cost {
            kind: DropKind::Item,
            id: *id,
            count: u64::from(*count),
        })
        .collect();
    if gold > 0 {
        costs.push(Cost {
            kind: DropKind::Resource,
            id: 1,
            count: u64::from(gold),
        });
    }
    inventory.spend(ledger, &costs).ok()
}

fn fits(ctx: &Ctx<'_>, template_id: u32, ship_template_id: u32) -> bool {
    let Some(ship) = ctx
        .gamedata
        .and_then(|data| data.ship_statistics(ship_template_id))
    else {
        return false;
    };
    let Some(row) = spweapon_stats(ctx).and_then(|rows| rows.get(&template_id).cloned()) else {
        return false;
    };
    let mut allowed = list(&row, "usability");
    if allowed.is_empty() {
        let kind = number(&row, "type");
        allowed = rows(ctx, "spweapon_type")
            .and_then(|rows| rows.get(&kind))
            .map(|r| list(r, "ship_type"))
            .unwrap_or_default();
    }
    let ship_type = ship.kind.unwrap_or(0);
    allowed.contains(&ship_type)
        && (number(&row, "unique") == 0
            || ctx
                .gamedata
                .and_then(|data| data.ship_template(ship_template_id))
                .is_some_and(|template| number(&row, "unique") == template.group_type))
}

fn store_weapon(state: &mut SpWeaponState, info: &Spweaponinfo, owner: u32) {
    state.weapons.insert(info.id, info.encode_to_vec());
    state.owners.insert(info.id, owner);
}

fn store_state(doc: &mut crate::player::document::PlayerDocument, state: SpWeaponState) {
    doc.spweapons = Some(state);
}

pub(crate) fn return_ships_to_bag(
    ctx: &Ctx<'_>,
    doc: &mut crate::player::document::PlayerDocument,
    ship_ids: &[u32],
) -> Option<()> {
    let mut state = initial_state(ctx, doc)?;
    for owner in state.owners.values_mut() {
        if ship_ids.contains(owner) {
            *owner = 0;
        }
    }
    store_state(doc, state);
    Some(())
}

fn random_below(range: u64, mut random: impl FnMut() -> Option<u32>) -> Option<u32> {
    let limit = (1_u64 << 32) / range * range;
    loop {
        let value = u64::from(random()?);
        if value < limit {
            return Some((value % range) as u32);
        }
    }
}

fn roll_attributes(
    max_1: u32,
    max_2: u32,
    least: u32,
    mut random: impl FnMut() -> Option<u32>,
) -> Option<(u32, u32)> {
    let mut roll = |max: u32| {
        let minimum = least.min(max);
        Some(minimum + random_below(u64::from(max - minimum) + 1, &mut random)?)
    };
    Some((roll(max_1)?, roll(max_2)?))
}

fn random_value() -> Option<u32> {
    let mut bytes = [0; 4];
    getrandom::fill(&mut bytes).ok()?;
    Some(u32::from_ne_bytes(bytes))
}

pub fn equip(ctx: &Ctx<'_>, commander: Commander, request: Cs14201) -> Option<Sc14202> {
    let snapshot = ctx.snapshot?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = initial_state(ctx, doc).ok_or(())?;
        if !crate::login::roster::Roster::new(snapshot, ctx.grant, doc)
            .owned_ids()
            .contains(&request.ship_id)
        {
            return Err(());
        }
        let ship_template_id = crate::wire::WireMessage::parse(
            &crate::login::roster::Roster::new(snapshot, ctx.grant, doc)
                .ship_bytes(request.ship_id)
                .ok_or(())?,
        )
        .and_then(|ship| ship.last_varint(3))
        .and_then(|id| u32::try_from(id).ok())
        .ok_or(())?;
        let current = state
            .owners
            .iter()
            .find_map(|(id, owner)| (*owner == request.ship_id).then_some(*id));
        if request.spweapon_id == 0 {
            let capacity = Sc14001::decode(snapshot.payload(14001).ok_or(())?)
                .map_err(|_| ())?
                .spweapon_bag_size as usize;
            if current.is_none()
                || state.owners.values().filter(|owner| **owner == 0).count() >= capacity
            {
                return Err(());
            }
            state.owners.insert(current.unwrap(), 0);
        } else {
            let info = weapon(&state, request.spweapon_id, 0).ok_or(())?;
            if !fits(ctx, info.template_id, ship_template_id) {
                return Err(());
            }
            if let Some(old) = current {
                state.owners.insert(old, 0);
            }
            state.owners.insert(request.spweapon_id, request.ship_id);
        }
        store_state(doc, state);
        Ok::<_, ()>(())
    })?;
    Some(Sc14202 {
        result: u32::from(result.is_err()),
    })
}

pub fn upgrade(ctx: &Ctx<'_>, commander: Commander, request: Cs14203) -> Option<Sc14204> {
    let snapshot = ctx.snapshot?;
    let inventory = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    let stats = spweapon_stats(ctx)?;
    let upgrades = rows_by_id(ctx, "spweapon_upgrade")?;
    let data = ctx.gamedata?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = initial_state(ctx, doc).ok_or(())?;
        let mut target = weapon(&state, request.spweapon_id, request.ship_id).ok_or(())?;
        let current_row = stats.get(&target.template_id).ok_or(())?;
        let mut fed = 0u32;
        let mut item_counts = BTreeMap::<u32, u32>::new();
        for id in &request.item_id_list {
            let item = data.item(*id).ok_or(())?;
            if item.usage.as_deref() != Some("usage_spweapon") {
                return Err(());
            }
            let points = item
                .usage_arg
                .as_ref()
                .and_then(Value::as_array)
                .and_then(|a| a.first())
                .and_then(Value::as_u64)
                .ok_or(())? as u32;
            fed = fed.checked_add(points).ok_or(())?;
            *item_counts.entry(*id).or_default() += 1;
        }
        let mut consumed = BTreeSet::new();
        for id in &request.spweapon_id_list {
            if *id == target.id || !consumed.insert(*id) {
                return Err(());
            }
            let other = weapon(&state, *id, 0)
                .or_else(|| {
                    let owner = state.owners.get(id).copied().unwrap_or(0);
                    if owner == 0 {
                        None
                    } else {
                        weapon(&state, *id, owner)
                    }
                })
                .ok_or(())?;
            let other_row = stats.get(&other.template_id).ok_or(())?;
            let config = upgrades.get(&number(other_row, "upgrade_id")).ok_or(())?;
            fed = fed
                .checked_add(number(config, "upgrade_supply_pt"))
                .ok_or(())?;
            state.weapons.remove(id);
            state.owners.remove(id);
        }
        let mut ledger = doc.inventory.clone().unwrap_or_default();
        let item_costs: Vec<_> = item_counts
            .iter()
            .map(|(id, count)| (*id, *count))
            .collect();
        let mut gold = 0u32;
        let mut level_costs = Vec::new();
        let points = target.pt.checked_add(fed).ok_or(())?;
        let mut threshold_total = 0u32;
        let mut reached = 0u32;
        let mut levels = 0u32;
        let mut template = target.template_id;
        loop {
            let row = stats.get(&template).ok_or(())?;
            let next_id = number(row, "next");
            let Some(next) = stats.get(&next_id) else {
                break;
            };
            let cfg = upgrades.get(&number(row, "upgrade_id")).ok_or(())?;
            reached = threshold_total;
            threshold_total = threshold_total
                .checked_add(number(cfg, "upgrade_use_pt"))
                .ok_or(())?;
            if threshold_total == reached || points < threshold_total {
                break;
            }
            let breakthrough = number(row, "rarity") < number(next, "rarity");
            if levels > 0 && breakthrough {
                break;
            }
            gold = gold
                .checked_add(number(cfg, "upgrade_use_gold"))
                .ok_or(())?;
            level_costs.extend(pairs(cfg, "upgrade_use_item"));
            template = next_id;
            levels += 1;
            if breakthrough {
                reached = threshold_total;
                break;
            }
            if number(row, "rarity") < number(next, "rarity") {
                break;
            }
        }
        if fed == 0 && template == target.template_id {
            return Err(());
        }
        let mut all_costs = item_costs;
        all_costs.extend(level_costs);
        let Some(next_ledger) = costs(&inventory, &ledger, &all_costs, gold) else {
            return Err(());
        };
        ledger = next_ledger;
        target.template_id = template;
        target.pt = points.min(threshold_total).saturating_sub(reached);
        doc.inventory = Some(ledger);
        store_weapon(&mut state, &target, request.ship_id);
        store_state(doc, state);
        let _ = current_row;
        Ok::<_, ()>(())
    })?;
    Some(Sc14204 {
        result: u32::from(result.is_err()),
    })
}

pub fn reforge(ctx: &Ctx<'_>, commander: Commander, request: Cs14205) -> Option<Sc14206> {
    let snapshot = ctx.snapshot?;
    let inventory = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    let stats = spweapon_stats(ctx)?;
    let upgrades = rows_by_id(ctx, "spweapon_upgrade")?;
    let mut reply = Sc14206 {
        result: 1,
        attr_temp_1: 0,
        attr_temp_2: 0,
    };
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = initial_state(ctx, doc).ok_or(())?;
        let mut target = weapon(&state, request.spweapon_id, request.ship_id).ok_or(())?;
        let row = stats.get(&target.template_id).ok_or(())?;
        if target.attr_temp_1 != 0
            || target.attr_temp_2 != 0
            || target.attr_1 == number(row, "value_1_random")
                && target.attr_2 == number(row, "value_2_random")
        {
            return Err(());
        }
        let config = upgrades.get(&number(row, "upgrade_id")).ok_or(())?;
        let ledger = costs(
            &inventory,
            &doc.inventory.clone().unwrap_or_default(),
            &pairs(config, "reset_use_item"),
            0,
        )
        .ok_or(())?;
        (target.attr_temp_1, target.attr_temp_2) = roll_attributes(
            number(row, "value_1_random"),
            number(row, "value_2_random"),
            1,
            random_value,
        )
        .ok_or(())?;
        reply.attr_temp_1 = target.attr_temp_1;
        reply.attr_temp_2 = target.attr_temp_2;
        reply.result = 0;
        doc.inventory = Some(ledger);
        store_weapon(&mut state, &target, request.ship_id);
        store_state(doc, state);
        Ok::<_, ()>(())
    })?;
    if result.is_err() {
        reply.result = 1;
    }
    Some(reply)
}

pub fn confirm(ctx: &Ctx<'_>, commander: Commander, request: Cs14207) -> Option<Sc14208> {
    let snapshot = ctx.snapshot?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = initial_state(ctx, doc).ok_or(())?;
        let mut target = weapon(&state, request.spweapon_id, request.ship_id).ok_or(())?;
        if request.cmd == CONFIRM_EXCHANGE {
            target.attr_1 = target.attr_temp_1;
            target.attr_2 = target.attr_temp_2;
        }
        target.attr_temp_1 = 0;
        target.attr_temp_2 = 0;
        store_weapon(&mut state, &target, request.ship_id);
        store_state(doc, state);
        Ok::<_, ()>(())
    })?;
    let _ = snapshot;
    Some(Sc14208 {
        result: u32::from(result.is_err()),
    })
}

pub fn craft(ctx: &Ctx<'_>, commander: Commander, request: Cs14209) -> Option<Sc14210> {
    let snapshot = ctx.snapshot?;
    let inventory = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    let stats = spweapon_stats(ctx)?;
    let upgrades = rows(ctx, "spweapon_upgrade")?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = initial_state(ctx, doc).ok_or(())?;
        let bag_size = Sc14001::decode(snapshot.payload(14001).ok_or(())?)
            .map_err(|_| ())?
            .spweapon_bag_size as usize;
        if state.owners.values().filter(|owner| **owner == 0).count() >= bag_size {
            return Err(());
        }
        let mut points = 0u32;
        let mut fed_items = std::collections::BTreeMap::<u32, u64>::new();
        for item_id in &request.item_id_list {
            let item = ctx.gamedata.ok_or(())?.item(*item_id).ok_or(())?;
            if item.usage.as_deref() != Some("usage_spweapon") {
                return Err(());
            }
            let value = item
                .usage_arg
                .as_ref()
                .and_then(|v| v.as_array().and_then(|a| a.first()).or(Some(v)))
                .and_then(Value::as_u64)
                .and_then(|v| u32::try_from(v).ok())
                .ok_or(())?;
            points = points.checked_add(value).ok_or(())?;
            let count = fed_items.entry(*item_id).or_default();
            *count = count.checked_add(1).ok_or(())?;
        }
        let mut used_weapons = std::collections::BTreeSet::new();
        for id in &request.spweapon_id_list {
            if !used_weapons.insert(*id) {
                return Err(());
            }
            let owner = state.owners.get(id).copied().ok_or(())?;
            if owner != 0 {
                return Err(());
            }
            let info = weapon(&state, *id, 0).ok_or(())?;
            let row = stats.get(&info.template_id).ok_or(())?;
            let upgrade_id = number(row, "upgrade_id");
            let supply = upgrades
                .get(&upgrade_id)
                .map(|v| number(v, "upgrade_supply_pt"))
                .unwrap_or(0);
            points = points.checked_add(supply).ok_or(())?;
        }
        let mut base_id = request.template_id;
        let mut base = stats.get(&base_id).ok_or(())?;
        for _ in 0..32 {
            let upgrade_id = number(base, "upgrade_id");
            let create_pt = upgrades
                .get(&upgrade_id)
                .map(|v| number(v, "create_use_pt"))
                .unwrap_or(0);
            if create_pt > 0 {
                break;
            }
            base_id = number(base, "prev");
            if base_id == 0 {
                return Err(());
            }
            base = stats.get(&base_id).ok_or(())?;
        }
        let base_upgrade = upgrades.get(&number(base, "upgrade_id")).ok_or(())?;
        let create_pt = number(base_upgrade, "create_use_pt");
        if create_pt == 0 || points < create_pt {
            return Err(());
        }
        let mut payments = Vec::<Cost>::new();
        for (id, count) in &fed_items {
            payments.push(Cost {
                kind: DropKind::Item,
                id: *id,
                count: *count,
            });
        }
        for (id, count) in
            pair_entries(base_upgrade.get("create_use_item").unwrap_or(&Value::Null)).ok_or(())?
        {
            payments.push(Cost {
                kind: DropKind::Item,
                id,
                count: u64::from(count),
            });
        }
        let mut gold = u64::from(number(base_upgrade, "create_use_gold"));
        let mut template_id = base_id;
        let mut current_points = points;
        let mut spent_threshold = create_pt;
        let mut target_seen = request.template_id == base_id;
        for _ in 0..32 {
            let current = stats.get(&template_id).ok_or(())?;
            let next_id = number(current, "next");
            if next_id == 0 {
                break;
            }
            let next = stats.get(&next_id).ok_or(())?;
            let upgrade = upgrades.get(&number(current, "upgrade_id")).ok_or(())?;
            let threshold = spent_threshold
                .checked_add(number(upgrade, "upgrade_use_pt"))
                .ok_or(())?;
            if current_points < threshold {
                break;
            }
            gold = gold
                .checked_add(u64::from(number(upgrade, "upgrade_use_gold")))
                .ok_or(())?;
            for (id, count) in
                pair_entries(upgrade.get("upgrade_use_item").unwrap_or(&Value::Null)).ok_or(())?
            {
                payments.push(Cost {
                    kind: DropKind::Item,
                    id,
                    count: u64::from(count),
                });
            }
            current_points = current_points.min(threshold);
            spent_threshold = threshold;
            template_id = next_id;
            target_seen |= template_id == request.template_id;
            if number(current, "rarity") < number(next, "rarity") {
                break;
            }
        }
        if template_id != request.template_id || !target_seen {
            return Err(());
        }
        if gold > 0 {
            payments.push(Cost {
                kind: DropKind::Resource,
                id: 1,
                count: gold,
            });
        }
        let ledger = inventory
            .spend(&doc.inventory.clone().unwrap_or_default(), &payments)
            .map_err(|_| ())?;
        for id in used_weapons {
            state.weapons.remove(&id);
            state.owners.remove(&id);
        }
        let id = state
            .weapons
            .keys()
            .next_back()
            .copied()
            .unwrap_or(0)
            .checked_add(1)
            .ok_or(())?;
        let max_1 = number(stats.get(&template_id).ok_or(())?, "value_1_random");
        let max_2 = number(stats.get(&template_id).ok_or(())?, "value_2_random");
        let (attr_1, attr_2) = roll_attributes(max_1, max_2, 0, random_value).ok_or(())?;
        let info = Spweaponinfo {
            id,
            template_id,
            attr_1,
            attr_2,
            attr_temp_1: 0,
            attr_temp_2: 0,
            effect: number(stats.get(&template_id).ok_or(())?, "effect_id"),
            pt: current_points.saturating_sub(spent_threshold),
        };
        store_weapon(&mut state, &info, 0);
        if !state.valid() {
            return Err(());
        }
        doc.spweapons = Some(state);
        doc.inventory = Some(ledger);
        Ok::<Spweaponinfo, ()>(info)
    });
    match result {
        Some(Ok(spweapon)) => Some(Sc14210 {
            result: 0,
            spweapon: Some(spweapon),
        }),
        _ => Some(Sc14210 {
            result: 1,
            spweapon: None,
        }),
    }
}

fn pair_entries(value: &Value) -> Option<Vec<(u32, u32)>> {
    if value.is_null() {
        return Some(Vec::new());
    }
    value
        .as_array()?
        .iter()
        .map(|row| {
            let row = row.as_array()?;
            Some((
                u32::try_from(row.first()?.as_u64()?).ok()?,
                u32::try_from(row.get(1)?.as_u64()?).ok()?,
            ))
        })
        .collect()
}

pub fn project_bag(payload: &[u8], state: &SpWeaponState) -> Option<Vec<u8>> {
    let mut message = Sc14001::decode(payload).ok()?;
    message.spweapon_list = state
        .weapons
        .iter()
        .filter_map(|(id, bytes)| {
            (state.owners.get(id).copied().unwrap_or(0) == 0)
                .then(|| Spweaponinfo::decode(bytes.as_slice()).ok())
                .flatten()
        })
        .collect();
    Some(message.encode_to_vec())
}

pub fn project_ships(payload: &[u8], packet_id: u16, state: &SpWeaponState) -> Option<Vec<u8>> {
    let mut message = crate::wire::WireMessage::parse(payload)?;
    for field in &mut message.fields {
        if field.tag != 1 {
            continue;
        }
        let crate::wire::WireValue::LengthDelimited(bytes) = &mut field.value else {
            return None;
        };
        let mut ship = crate::wire::WireMessage::parse(bytes)?;
        let id = u32::try_from(ship.last_varint(1)?).ok()?;
        ship.fields.retain(|field| field.tag != 23);
        if let Some((weapon_id, _)) = state.owners.iter().find(|(_, owner)| **owner == id) {
            ship.fields.push(crate::wire::WireField {
                tag: 23,
                value: crate::wire::WireValue::LengthDelimited(
                    state.weapons.get(weapon_id)?.clone(),
                ),
            });
        }
        *bytes = ship.encode();
    }
    let _ = packet_id;
    Some(message.encode())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_weapon(id: u32) -> Spweaponinfo {
        Spweaponinfo {
            id,
            template_id: 1010100,
            attr_1: 2,
            attr_2: 1,
            attr_temp_1: 0,
            attr_temp_2: 0,
            effect: 0,
            pt: 0,
        }
    }

    #[test]
    fn attribute_rolls_use_independent_draws_and_configured_ranges() {
        let mut draws = [u32::MAX, 5, 6].into_iter();
        assert_eq!(roll_attributes(3, 7, 1, || draws.next()), Some((3, 7)));
        let mut draws = [0, 0].into_iter();
        assert_eq!(roll_attributes(0, 4, 0, || draws.next()), Some((0, 0)));
        assert_eq!(random_below(3, || None), None);
    }

    #[test]
    fn projects_weapon_between_bag_and_ship_frames() {
        let info = test_weapon(77);
        let mut state = SpWeaponState::default();
        state.weapons.insert(77, info.encode_to_vec());
        state.owners.insert(77, 0);
        let bag = Sc14001 {
            equip_list: Vec::new(),
            ship_id_list: Vec::new(),
            spweapon_list: Vec::new(),
            spweapon_bag_size: 100,
        };
        let bag_projected = Sc14001::decode(
            project_bag(&bag.encode_to_vec(), &state)
                .unwrap()
                .as_slice(),
        )
        .unwrap();
        assert_eq!(bag_projected.spweapon_list.len(), 1);
        assert_eq!(bag_projected.spweapon_list[0].id, 77);

        state.owners.insert(77, 42);
        let mut ship = crate::wire::WireMessage::default();
        ship.set_varint(1, 42);
        ship.set_varint(23, 123);
        let mut ships = crate::wire::WireMessage::default();
        ships.fields.push(crate::wire::WireField {
            tag: 1,
            value: crate::wire::WireValue::LengthDelimited(ship.encode()),
        });
        let projected = project_ships(&ships.encode(), 12001, &state).unwrap();
        let projected = crate::wire::WireMessage::parse(&projected).unwrap();
        let ship = crate::wire::WireMessage::parse(
            projected.repeated(1).next().unwrap().as_bytes().unwrap(),
        )
        .unwrap();
        let bytes = ship.repeated(23).next().unwrap().as_bytes().unwrap();
        assert_eq!(Spweaponinfo::decode(bytes).unwrap().id, 77);
    }
}
