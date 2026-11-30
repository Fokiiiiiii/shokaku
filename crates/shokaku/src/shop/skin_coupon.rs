use super::normal::{amount, entry, grant_rewards, window};
use crate::{
    inventory::ledger::{Cost, DropKind, Inventory},
    network::router::Ctx,
    player::document::PlayerDocument,
    proto::{Dropinfo, Sc12201},
};
use prost::Message;
use serde_json::Value;
use std::{
    collections::{BTreeSet, hash_map::RandomState},
    hash::BuildHasher,
};

pub(crate) fn voucher_discount(args: &Value, usage: &str, shop_id: u32) -> Option<u32> {
    let eligible = entry(args, 0);
    let allowed = match usage {
        "usage_skin_discount" => {
            let shops = super::shop_config::sequence(eligible);
            (shops.len() == 1 && shops[0].as_u64() == Some(0))
                || shops
                    .iter()
                    .any(|id| id.as_u64() == Some(u64::from(shop_id)))
        }
        "usage_shop_discount" => eligible.as_u64() == Some(u64::from(shop_id)),
        _ => false,
    };
    allowed.then(|| amount(entry(args, 1)))
}

pub(crate) fn buy_discounted(
    ctx: &Ctx<'_>,
    doc: &mut PlayerDocument,
    inv: &Inventory,
    shop_id: u32,
    discount: u32,
    coupon: Option<Cost>,
) -> Result<Dropinfo, ()> {
    let data = ctx.gamedata.ok_or(())?;
    let shop = data.shop_template(shop_id).ok_or(())?;
    let now = ctx.clock.unix_seconds();
    if shop["genre"].as_str() != Some("skin_shop")
        || shop["type"].as_u64() != Some(6)
        || !window(&shop["time"], &doc.region, now)
    {
        return Err(());
    }
    let skin = amount(entry(&shop["effect_args"], 0));
    if data.skin(skin).is_none() {
        return Err(());
    }
    let tag_price = amount(&shop["resource_num"]);
    let discount_time = &shop["discount_time"];
    let price = if coupon.is_some()
        && (discount_time.as_array().is_some_and(Vec::is_empty)
            || window(discount_time, &doc.region, now))
    {
        (u64::from(tag_price) * u64::from(100 - amount(&shop["discount"]).min(100))).div_ceil(100)
            as u32
    } else {
        tag_price
    };
    let mut costs = coupon.into_iter().collect::<Vec<_>>();
    let difference = price.saturating_sub(discount);
    if difference != 0 {
        costs.push(Cost {
            kind: DropKind::Resource,
            id: amount(&shop["resource_type"]),
            count: u64::from(difference),
        });
    }
    let award = Dropinfo {
        r#type: 7,
        id: skin,
        number: 1,
    };
    spend_and_grant(ctx, doc, inv, &costs, std::slice::from_ref(&award))?;
    Ok(award)
}

fn spend_and_grant(
    ctx: &Ctx<'_>,
    doc: &mut PlayerDocument,
    inv: &Inventory,
    costs: &[Cost],
    awards: &[Dropinfo],
) -> Result<(), ()> {
    let ledger = inv
        .spend(&doc.inventory.clone().unwrap_or_default(), costs)
        .map_err(|_| ())?;
    doc.inventory = Some(grant_rewards(ctx, doc, inv, &ledger, awards).map_err(|_| ())?);
    Ok(())
}

pub(crate) fn open_pack(
    ctx: &Ctx<'_>,
    doc: &mut PlayerDocument,
    inv: &Inventory,
    cost: Cost,
    args: &Value,
    extras: &[(u32, u32, u32)],
) -> Result<Vec<Dropinfo>, ()> {
    let data = ctx.gamedata.ok_or(())?;
    let ledger = inv
        .spend(
            &doc.inventory.clone().unwrap_or_default(),
            std::slice::from_ref(&cost),
        )
        .map_err(|_| ())?;
    let baseline = ctx
        .snapshot
        .and_then(|s| s.payload(12201))
        .and_then(|p| Sc12201::decode(p).ok())
        .unwrap_or_default();
    let mut owned: BTreeSet<_> = baseline
        .skin_list
        .into_iter()
        .filter(|skin| skin.time == 0)
        .map(|skin| skin.id)
        .collect();
    if let Some(gm) = &doc.gm {
        owned.extend(&gm.skins);
    }
    let pool = super::shop_config::sequence(entry(args, 2));
    if pool.is_empty() {
        return Err(());
    }
    let mut available: BTreeSet<_> = pool
        .into_iter()
        .map(amount)
        .filter(|id| !owned.contains(id) && data.skin(*id).is_some())
        .collect();
    let random = RandomState::new();
    let mut awards = Vec::new();
    for draw in 0..cost.count {
        let index = random.hash_one(draw);
        let award = draw_pack_skin(&mut available, index, amount(entry(args, 1)));
        awards.push(award);
    }
    for &(kind, id, count) in extras {
        if kind == 2 && data.item(id).is_none() {
            continue;
        }
        awards.push(Dropinfo {
            r#type: kind,
            id,
            number: u32::try_from(u64::from(count).checked_mul(cost.count).ok_or(())?)
                .map_err(|_| ())?,
        });
    }
    doc.inventory = Some(grant_rewards(ctx, doc, inv, &ledger, &awards).map_err(|_| ())?);
    Ok(awards)
}

fn draw_pack_skin(available: &mut BTreeSet<u32>, draw: u64, fallback: u32) -> Dropinfo {
    if let Some(id) = (!available.is_empty())
        .then(|| {
            available
                .iter()
                .nth((draw % available.len() as u64) as usize)
                .copied()
        })
        .flatten()
    {
        available.remove(&id);
        Dropinfo {
            r#type: 7,
            id,
            number: 1,
        }
    } else {
        Dropinfo {
            r#type: 1,
            id: 4,
            number: fallback,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn voucher_checks_wildcard_and_shop_restrictions() {
        use serde_json::json;
        assert_eq!(
            voucher_discount(&json!([[0], 780]), "usage_skin_discount", 70001),
            Some(780)
        );
        assert_eq!(
            voucher_discount(&json!([[70002], 780]), "usage_skin_discount", 70001),
            None
        );
        assert_eq!(
            voucher_discount(&json!([70002, 780]), "usage_shop_discount", 70002),
            Some(780)
        );
    }

    #[test]
    fn skin_pack_does_not_repeat_skins_and_pays_fallback_after_last_skin() {
        let mut available = BTreeSet::from([101031, 101041]);
        let first = draw_pack_skin(&mut available, 1, 680);
        let next = draw_pack_skin(&mut available, 2, 680);
        assert_eq!(
            (first.r#type, first.id, next.r#type, next.id),
            (7, 101041, 7, 101031)
        );
        assert_eq!(
            draw_pack_skin(&mut available, 0, 680),
            Dropinfo {
                r#type: 1,
                id: 4,
                number: 680
            }
        );
    }
}
