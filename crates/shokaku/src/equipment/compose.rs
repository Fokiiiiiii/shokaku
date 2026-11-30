use std::collections::BTreeMap;

use prost::Message;

use crate::inventory::ledger::{Cost, DropKind, Inventory};
use crate::network::router::{Commander, Ctx};
use crate::packet::Packet;
use crate::proto::{Cs14006, Sc14001, Sc14007};

pub struct Compose;
impl Packet for Compose {
    const REQUEST: u16 = 14006;
    const RESPONSE: u16 = 14007;
    type Request = Cs14006;
    type Response = Sc14007;
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, request: Cs14006) -> Option<Sc14007> {
    let snapshot = ctx.snapshot?;
    let capacity = snapshot.equipment_capacity()?;
    let inventory = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    let bag = snapshot.payload(14001)?;
    let rows = &ctx.gamedata?.equipment_compositions;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let row = rows.get(&request.id).ok_or(())?;
        let number = |key| {
            row.get(key)
                .and_then(|v| v.as_u64())
                .and_then(|n| u32::try_from(n).ok())
                .ok_or(())
        };
        let equip_id = number("equip_id")?;
        let material = number("material_id")?;
        let material_count = number("material_num")?;
        let gold = number("gold_num")?;
        if request.num == 0
            || equip_id == 0
            || !ctx
                .gamedata
                .ok_or(())?
                .equipment_templates
                .contains_key(&equip_id)
        {
            return Err(());
        }
        let mut state = doc.equipment.clone().unwrap_or_default();
        let payload = crate::login::projection::equipment(bag, doc).ok_or(())?;
        let mut counts = BTreeMap::<u32, u32>::new();
        for item in Sc14001::decode(payload.as_slice())
            .map_err(|_| ())?
            .equip_list
        {
            let count = counts.entry(item.id).or_default();
            *count = count.checked_add(item.count).ok_or(())?;
        }
        let increase = doc
            .normal_shop
            .as_ref()
            .map_or(0, |shop| crate::shop::normal::capacity(shop, 11));
        let capacity = capacity.saturating_add(increase);
        let total: u64 = counts.values().map(|&count| u64::from(count)).sum();
        if total + u64::from(request.num) > u64::from(capacity) {
            return Err(());
        }
        let mut costs = Vec::new();
        if gold > 0 {
            costs.push(Cost {
                kind: DropKind::Resource,
                id: 1,
                count: u64::from(gold) * u64::from(request.num),
            });
        }
        if material_count > 0 {
            costs.push(Cost {
                kind: DropKind::Item,
                id: material,
                count: u64::from(material_count) * u64::from(request.num),
            });
        }
        let ledger = inventory
            .spend(&doc.inventory.clone().unwrap_or_default(), &costs)
            .map_err(|_| ())?;
        let count = counts
            .get(&equip_id)
            .copied()
            .unwrap_or(0)
            .checked_add(request.num)
            .ok_or(())?;
        state.counts.insert(equip_id, count);
        if !state.valid() {
            return Err(());
        }
        doc.equipment = Some(state);
        doc.inventory = Some(ledger);
        Ok::<_, ()>(())
    })?;
    Some(Sc14007 {
        result: u32::from(result.is_err()),
    })
}
