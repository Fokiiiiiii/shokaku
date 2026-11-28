use crate::{
    inventory::ledger::{Cost, Delta, DropKind, Inventory, Ledger},
    network::router::{Commander, Ctx},
    packet::Packet,
    player::document::PlayerDocument,
    proto::{Cs30008, Cs30010, Cs30012, Sc30009, Sc30011, Sc30013},
};
use prost::Message;
use std::collections::BTreeMap;

const RESULT_OK: u32 = 0;
const RESULT_FAILED: u32 = 1;
const RESOURCE_GOLD: u32 = 1;
const RESOURCE_OIL: u32 = 2;
const RESOURCE_STORE_GOLD: u32 = 16;
const RESOURCE_STORE_OIL: u32 = 17;

pub struct DeleteArchivedMail;
impl Packet for DeleteArchivedMail {
    const REQUEST: u16 = 30008;
    const RESPONSE: u16 = 30009;
    type Request = Cs30008;
    type Response = Sc30009;
}

pub struct ExtendMailStorage;
impl Packet for ExtendMailStorage {
    const REQUEST: u16 = 30010;
    const RESPONSE: u16 = 30011;
    type Request = Cs30010;
    type Response = Sc30011;
}

pub struct WithdrawStoredResources;
impl Packet for WithdrawStoredResources {
    const REQUEST: u16 = 30012;
    const RESPONSE: u16 = 30013;
    type Request = Cs30012;
    type Response = Sc30013;
}

pub fn delete_archived(ctx: &Ctx<'_>, commander: Commander, req: Cs30008) -> Option<Sc30009> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let Some(mailbox) = doc.mailbox.as_mut() else {
            return Err(());
        };
        mailbox.archive.remove(&req.mail_id).ok_or(())
    })?;
    Some(Sc30009 {
        result: if result.is_ok() {
            RESULT_OK
        } else {
            RESULT_FAILED
        },
    })
}

fn extend(
    doc: &mut PlayerDocument,
    base: &Inventory,
    level: u32,
    arg: u32,
    current: &serde_json::Value,
    next_exists: bool,
) -> Result<(), ()> {
    if !next_exists {
        return Err(());
    }
    let field = match arg {
        1 => "upgrade_gold",
        4 => "upgrade_gem",
        _ => return Err(()),
    };
    let price = current
        .get(field)
        .and_then(serde_json::Value::as_u64)
        .filter(|n| *n > 0)
        .ok_or(())?;
    let ledger = base
        .spend(
            &doc.inventory.clone().unwrap_or_default(),
            &[Cost {
                kind: DropKind::Resource,
                id: arg,
                count: price,
            }],
        )
        .map_err(|_| ())?;
    doc.inventory = Some(ledger);
    doc.mail_storage_level = Some(level + 1);
    Ok(())
}

pub fn extend_storage(ctx: &Ctx<'_>, commander: Commander, req: Cs30010) -> Option<Sc30011> {
    let snapshot = ctx.snapshot?;
    let player = crate::proto::Sc11003::decode(snapshot.payload(11003)?).ok()?;
    let base = inventory(ctx)?;
    let data = ctx.gamedata?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let level = doc.mail_storage_level.unwrap_or(player.mail_storeroom_lv);
        let current = data.world_config("mail_storeroom", level).ok_or(())?;
        extend(
            doc,
            &base,
            level,
            req.arg,
            current,
            data.world_config("mail_storeroom", level + 1).is_some(),
        )
    })?;
    Some(Sc30011 {
        result: if result.is_ok() {
            RESULT_OK
        } else {
            RESULT_FAILED
        },
    })
}

fn transfer(
    inventory: &Inventory,
    ledger: &Ledger,
    oil: u32,
    gold: u32,
    max_oil: u32,
    max_gold: u32,
) -> Option<Ledger> {
    if oil == 0 && gold == 0 {
        return None;
    }
    let effective = inventory.effective(ledger);
    if u64::from(oil) > effective.balance(DropKind::Resource, RESOURCE_STORE_OIL)
        || u64::from(gold) > effective.balance(DropKind::Resource, RESOURCE_STORE_GOLD)
        || effective
            .balance(DropKind::Resource, RESOURCE_OIL)
            .checked_add(u64::from(oil))?
            > u64::from(max_oil)
        || effective
            .balance(DropKind::Resource, RESOURCE_GOLD)
            .checked_add(u64::from(gold))?
            > u64::from(max_gold)
    {
        return None;
    }
    let mut changes = BTreeMap::<(DropKind, u32), i64>::new();
    for (id, amount) in [
        (RESOURCE_OIL, i64::from(oil)),
        (RESOURCE_STORE_OIL, -i64::from(oil)),
        (RESOURCE_GOLD, i64::from(gold)),
        (RESOURCE_STORE_GOLD, -i64::from(gold)),
    ] {
        if amount != 0 {
            changes.insert((DropKind::Resource, id), amount);
        }
    }
    let mut deltas = BTreeMap::<(DropKind, u32), i64>::new();
    for delta in &ledger.deltas {
        let total = deltas.entry((delta.kind.clone(), delta.id)).or_default();
        *total = total.checked_add(delta.amount)?;
    }
    for ((kind, id), amount) in changes {
        let total = deltas.entry((kind, id)).or_default();
        *total = total.checked_add(amount)?;
    }
    let next = Ledger {
        deltas: deltas
            .into_iter()
            .filter_map(|((kind, id), amount)| (amount != 0).then_some(Delta { kind, id, amount }))
            .collect(),
    };
    let next_inventory = inventory.effective(&next);
    for id in [
        RESOURCE_GOLD,
        RESOURCE_OIL,
        RESOURCE_STORE_GOLD,
        RESOURCE_STORE_OIL,
    ] {
        let before = effective.balance(DropKind::Resource, id);
        let after = next_inventory.balance(DropKind::Resource, id);
        if after < before && (id == RESOURCE_GOLD || id == RESOURCE_OIL) {
            return None;
        }
    }
    Some(next)
}

fn inventory(ctx: &Ctx<'_>) -> Option<Inventory> {
    Inventory::from_login(ctx.snapshot?.payload(11003)?, ctx.snapshot?.payload(15001)?)
}

fn apply_transfer(
    doc: &mut PlayerDocument,
    inventory: &Inventory,
    oil: u32,
    gold: u32,
    max_oil: u32,
    max_gold: u32,
) -> Result<(), ()> {
    let ledger = doc.inventory.clone().unwrap_or_default();
    let next = transfer(inventory, &ledger, oil, gold, max_oil, max_gold).ok_or(())?;
    doc.inventory = Some(next);
    Ok(())
}

pub fn withdraw(ctx: &Ctx<'_>, commander: Commander, req: Cs30012) -> Option<Sc30013> {
    let Some(inventory) = inventory(ctx) else {
        return Some(Sc30013 {
            result: RESULT_FAILED,
        });
    };
    let Some(gamedata) = ctx.gamedata else {
        return Some(Sc30013 {
            result: RESULT_FAILED,
        });
    };
    let Some(max_oil) = gamedata
        .gameset("max_oil")
        .and_then(|setting| u32::try_from(setting.key_value).ok())
    else {
        return Some(Sc30013 {
            result: RESULT_FAILED,
        });
    };
    let Some(max_gold) = gamedata
        .gameset("max_gold")
        .and_then(|setting| u32::try_from(setting.key_value).ok())
    else {
        return Some(Sc30013 {
            result: RESULT_FAILED,
        });
    };
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        apply_transfer(doc, &inventory, req.oil, req.gold, max_oil, max_gold)
    })?;
    Some(Sc30013 {
        result: if result.is_ok() {
            RESULT_OK
        } else {
            RESULT_FAILED
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proto::{Resource, Sc11003, Sc15001};
    use prost::Message;

    fn inventory() -> Inventory {
        let mut player = Sc11003::default();
        player.resource_list.extend([
            Resource {
                r#type: RESOURCE_OIL,
                num: 20,
            },
            Resource {
                r#type: RESOURCE_GOLD,
                num: 30,
            },
            Resource {
                r#type: RESOURCE_STORE_OIL,
                num: 100,
            },
            Resource {
                r#type: RESOURCE_STORE_GOLD,
                num: 200,
            },
        ]);
        Inventory::from_login(&player.encode_to_vec(), &Sc15001::default().encode_to_vec()).unwrap()
    }

    #[test]
    fn storage_upgrade_spends_and_persists_level() {
        let base = inventory();
        let mut doc = PlayerDocument::default();
        let config = serde_json::json!({"upgrade_gold": 10, "upgrade_gem": 0});
        assert!(extend(&mut doc, &base, 1, 1, &config, true).is_ok());
        assert_eq!(doc.mail_storage_level, Some(2));
        assert_eq!(
            base.effective(doc.inventory.as_ref().unwrap())
                .balance(DropKind::Resource, 1),
            20
        );
        assert!(extend(&mut doc, &base, 2, 1, &config, false).is_err());
        assert_eq!(doc.mail_storage_level, Some(2));
    }

    #[test]
    fn archived_mail_deletion_changes_only_existing_archive_entries() {
        let mut mailbox = crate::mail::lists::Mailbox::default();
        mailbox.archive.insert(5, vec![1]);
        assert!(mailbox.archive.remove(&5).is_some());
        assert!(mailbox.archive.remove(&5).is_none());
    }

    #[test]
    fn stored_resource_withdrawal_transfers_balances_atomically() {
        let inventory = inventory();
        let next = transfer(&inventory, &Ledger::default(), 40, 70, 200, 200).unwrap();
        let effective = inventory.effective(&next);
        assert_eq!(effective.balance(DropKind::Resource, RESOURCE_OIL), 60);
        assert_eq!(
            effective.balance(DropKind::Resource, RESOURCE_STORE_OIL),
            60
        );
        assert_eq!(effective.balance(DropKind::Resource, RESOURCE_GOLD), 100);
        assert_eq!(
            effective.balance(DropKind::Resource, RESOURCE_STORE_GOLD),
            130
        );
        assert!(transfer(&inventory, &Ledger::default(), 101, 0, 200, 200).is_none());
        assert!(transfer(&inventory, &Ledger::default(), 40, 0, 59, 200).is_none());
    }
}
