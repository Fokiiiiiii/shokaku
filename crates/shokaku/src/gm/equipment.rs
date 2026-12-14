use crate::{
    gm::command as gm,
    network::router::{Commander, Ctx, Reply},
    player::document::PlayerDocument,
    proto::{Sc11101, Sc14001},
};
use prost::Message;

pub(crate) fn add(ctx: &Ctx<'_>, doc: &mut PlayerDocument, id: u32, count: u32) -> Option<u32> {
    ctx.gamedata?.equipment_templates.get(&id)?;
    if doc.equipment_layout.is_some() {
        let state = doc.equipment_mut();
        let quantity = state.counts.entry(id).or_default();
        *quantity = quantity.checked_add(count)?;
        return Some(*quantity);
    }
    let original = Sc14001::decode(ctx.snapshot?.payload(14001)?).ok()?;
    let baseline = original
        .equip_list
        .iter()
        .find(|item| item.id == id)
        .map_or(0, |item| item.count);
    let total = match doc.equipment.as_ref().and_then(|s| s.counts.get(&id)) {
        Some(&count) => count,
        None => u32::try_from(
            i64::from(baseline)
                + doc
                    .equipment_inventory_deltas
                    .get(&id)
                    .copied()
                    .unwrap_or(0),
        )
        .ok()?,
    }
    .checked_add(count)?;
    doc.equipment_mut().counts.insert(id, total);
    Some(total)
}

pub(crate) fn names(data: &crate::player::gamedata::GameData) -> impl Iterator<Item = (u32, &str)> {
    data.world_configs("equip_data_statistics")
        .filter(|(id, _)| data.equipment_templates.contains_key(id))
        .filter_map(|(id, row)| Some((id, row.get("name")?.as_str()?)))
        .filter(|(_, name)| !name.is_empty() && *name != "0")
}

pub(crate) fn command(
    ctx: &Ctx<'_>,
    commander: Commander,
    verb: &str,
    args: &str,
) -> Reply<Sc11101> {
    let Some(data) = ctx.gamedata else {
        return gm::response(1, gm::unavailable(ctx));
    };
    if verb == "find" {
        let query = args.to_lowercase();
        let matches = names(data)
            .filter(|(id, name)| {
                id.to_string().contains(&query)
                    || gm::normalize(name).to_lowercase().contains(&query)
            })
            .collect::<Vec<_>>();
        return gm::name_matches(ctx, &matches, 0);
    }
    if verb != "add" || args.is_empty() {
        return gm::response(1, gm::invalid(ctx));
    }
    let (key, count) = match args.rsplit_once(' ') {
        Some((key, count)) if count.bytes().all(|byte| byte.is_ascii_digit()) => {
            (key, count.parse::<u32>().ok().filter(|count| *count > 0))
        }
        _ => (args, Some(1)),
    };
    let Some(count) = count else {
        return gm::response(1, gm::invalid(ctx));
    };
    let id = match key.parse::<u32>() {
        Ok(id) => id,
        Err(_) => {
            let key = key.to_lowercase();
            let matches = names(data)
                .filter(|(_, name)| gm::normalize(name).to_lowercase() == key)
                .collect::<Vec<_>>();
            let [(id, _)] = matches.as_slice() else {
                return gm::name_matches(ctx, &matches, 1);
            };
            *id
        }
    };
    if !data.equipment_templates.contains_key(&id) {
        return gm::response(1, gm::invalid(ctx));
    }
    gm::change(ctx, commander, |doc| {
        let total = add(ctx, doc, id, count).ok_or_else(|| gm::unavailable(ctx))?;
        let bag = bag_push(ctx, doc)?;
        let label = gm::localized(
            ctx,
            ["付与しました", "Granted", "已发放", "已發放", "지급 완료"],
        );
        Ok(gm::response(0, format!("{label} {id} ×{count} (→ {total})")).with_push(14001, &bag))
    })
}

pub(crate) fn bag_push(ctx: &Ctx<'_>, doc: &PlayerDocument) -> Result<Sc14001, &'static str> {
    let payload = crate::login::projection::equipment(
        ctx.snapshot
            .and_then(|snapshot| snapshot.payload(14001))
            .ok_or_else(|| gm::unavailable(ctx))?,
        doc,
    )
    .ok_or_else(|| gm::unavailable(ctx))?;
    let mut bag = Sc14001::decode(payload.as_slice()).map_err(|_| gm::unavailable(ctx))?;
    bag.ship_id_list.clear();
    bag.spweapon_list.clear();
    bag.spweapon_bag_size = 0;
    Ok(bag)
}
