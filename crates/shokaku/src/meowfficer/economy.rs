use crate::{
    inventory::ledger::{Cost, Drop, DropKind, Inventory},
    network::router::{Commander, Ctx},
    player::document::MeowfficerEconomy,
    proto::{Cs25018, Dropinfo, Sc25019},
};
use prost::Message;
use serde::{Deserialize, Serialize};

const DAILY_LIMIT: u32 = 15;
const GOLD_PRICE: u64 = 1500;
const DAY_SECONDS: u64 = 86400;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PurchaseState {
    pub day: u64,
    pub count: u32,
}

pub fn day(now: u32, region: &str) -> u64 {
    let offset = match region {
        "JP" | "KR" => 9 * 3600,
        "CN" | "TW" => 8 * 3600,
        "EN" => 17 * 3600,
        _ => 0,
    };
    (u64::from(now) + offset) / DAY_SECONDS
}

pub fn usage(state: &PurchaseState, now: u32, region: &str) -> u32 {
    if state.day == day(now, region) {
        state.count
    } else {
        0
    }
}

fn purchase(
    inventory: &Inventory,
    ledger: &crate::inventory::ledger::Ledger,
    state: &PurchaseState,
    current_day: u64,
    count: u32,
    items: [u32; 3],
    mut roll: impl FnMut() -> u32,
) -> Result<
    (
        crate::inventory::ledger::Ledger,
        PurchaseState,
        Vec<Dropinfo>,
    ),
    (),
> {
    let used = if state.day == current_day {
        state.count
    } else {
        0
    };
    if count == 0 || count > DAILY_LIMIT.saturating_sub(used) || items.contains(&0) {
        return Err(());
    }
    let paid = count - u32::from(used == 0);
    let cost = u64::from(paid) * GOLD_PRICE;
    let spent = if cost == 0 {
        ledger.clone()
    } else {
        inventory
            .spend(
                ledger,
                &[Cost {
                    kind: DropKind::Resource,
                    id: 1,
                    count: cost,
                }],
            )
            .map_err(|_| ())?
    };
    let mut amounts = [0u32; 3];
    for _ in 0..count {
        let value = roll() % 100;
        let index = if value < 60 {
            0
        } else if value < 95 {
            1
        } else {
            2
        };
        amounts[index] += 1;
    }
    let awards: Vec<_> = amounts
        .into_iter()
        .enumerate()
        .filter(|(_, amount)| *amount > 0)
        .map(|(index, amount)| Dropinfo {
            r#type: 2,
            id: items[index],
            number: amount,
        })
        .collect();
    let drops: Vec<_> = awards
        .iter()
        .map(|award| Drop {
            kind: DropKind::Item,
            id: award.id,
            count: u64::from(award.number),
        })
        .collect();
    let ledger = inventory.grant(&spent, &drops).map_err(|_| ())?;
    Ok((
        ledger,
        PurchaseState {
            day: current_day,
            count: used + count,
        },
        awards,
    ))
}

pub fn reserve(ctx: &Ctx<'_>, commander: Commander, request: Cs25018) -> Option<Sc25019> {
    let snapshot = ctx.snapshot?;
    let data = ctx.gamedata?;
    let items = [
        data.commander_material(1)?.use_item,
        data.commander_material(2)?.use_item,
        data.commander_material(3)?.use_item,
    ];
    let inventory = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    let initial_usage = crate::proto::Sc25001::decode(snapshot.payload(25001)?)
        .ok()?
        .usage_count;
    let mut entropy = [0u8; 64];
    getrandom::fill(&mut entropy).ok()?;
    let mut words = entropy
        .as_chunks::<4>()
        .0
        .iter()
        .map(|v| u32::from_le_bytes(*v));
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let economy = doc
            .meowfficer_economy
            .clone()
            .unwrap_or_else(|| MeowfficerEconomy {
                purchase: PurchaseState {
                    day: day(ctx.clock.unix_seconds(), &doc.region),
                    count: doc
                        .meowfficer
                        .as_ref()
                        .map_or(initial_usage, |state| state.usage_count),
                },
            });
        let (ledger, purchase_state, awards) = purchase(
            &inventory,
            &doc.inventory.clone().unwrap_or_default(),
            &economy.purchase,
            day(ctx.clock.unix_seconds(), &doc.region),
            request.r#type,
            items,
            || words.next().unwrap_or(0),
        )?;
        doc.inventory = Some(ledger);
        doc.meowfficer_economy = Some(MeowfficerEconomy {
            purchase: purchase_state,
        });
        Ok::<_, ()>(awards)
    })?;
    Some(match result {
        Ok(awards) => Sc25019 { result: 0, awards },
        Err(_) => Sc25019 {
            result: 1,
            awards: vec![],
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proto::{Resource, Sc11003, Sc15001};
    use prost::Message;

    #[test]
    fn purchase_rarity_boundaries_and_daily_boundary() {
        let inventory = Inventory::from_login(
            &Sc11003 {
                resource_list: vec![Resource {
                    r#type: 1,
                    num: 3000,
                }],
                ..Default::default()
            }
            .encode_to_vec(),
            &Sc15001::default().encode_to_vec(),
        )
        .unwrap();
        let mut rolls = [59, 60, 95].into_iter();
        let (_, _, awards) = purchase(
            &inventory,
            &Default::default(),
            &PurchaseState::default(),
            2,
            3,
            [11, 12, 13],
            || rolls.next().unwrap(),
        )
        .unwrap();
        assert_eq!(
            awards
                .iter()
                .map(|award| (award.id, award.number))
                .collect::<Vec<_>>(),
            vec![(11, 1), (12, 1), (13, 1)]
        );
        assert_eq!(day(53_999, "JP"), 0);
        assert_eq!(day(54_000, "JP"), 1);
        assert_ne!(day(25_199, "EN"), day(25_200, "EN"));
        assert_ne!(day(57_599, "CN"), day(57_600, "CN"));
        assert!(
            purchase(
                &inventory,
                &Default::default(),
                &PurchaseState::default(),
                2,
                4,
                [11, 12, 13],
                || 0
            )
            .is_err()
        );
    }

    #[test]
    fn purchase_limit_cost_weights_and_reset() {
        let resources = Sc11003 {
            resource_list: vec![Resource {
                r#type: 1,
                num: 21000,
            }],
            ..Default::default()
        }
        .encode_to_vec();
        let items = Sc15001::default().encode_to_vec();
        let inventory = Inventory::from_login(&resources, &items).unwrap();
        let ledger = Default::default();
        let (ledger, state, awards) = purchase(
            &inventory,
            &ledger,
            &PurchaseState::default(),
            day(100_000, "JP"),
            3,
            [11, 12, 13],
            || 99,
        )
        .unwrap();
        assert_eq!(awards[0].id, 13);
        assert_eq!(
            inventory.effective(&ledger).balance(DropKind::Resource, 1),
            18000
        );
        assert_eq!(usage(&state, 100_000, "JP"), 3);
        assert_eq!(usage(&state, 200_000, "JP"), 0);
        assert!(
            purchase(
                &inventory,
                &ledger,
                &state,
                day(100_000, "JP"),
                13,
                [11, 12, 13],
                || 0
            )
            .is_err()
        );
    }
}
