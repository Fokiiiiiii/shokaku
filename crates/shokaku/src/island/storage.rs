use crate::inventory::ledger::{Cost, DropKind, Inventory, Ledger};
use crate::proto::{Cs21012, Sc21013, Sc21201};
use prost::Message;

pub struct IslandStorage;

impl crate::packet::Packet for IslandStorage {
    const REQUEST: u16 = 21012;
    const RESPONSE: u16 = 21013;
    type Request = Cs21012;
    type Response = Sc21013;
}

fn upgrade(
    snapshot: &mut Sc21201,
    config: &crate::island::config::IslandConfig,
    inventory: &Inventory,
    ledger: &Ledger,
) -> Option<Ledger> {
    let level = snapshot.island.public_data.storage_level.checked_add(1)?;
    let next = config.storage.get(&level)?;
    let costs: Vec<_> = next
        .upgrade_material
        .iter()
        .map(|[kind, id, count]| Cost {
            kind: DropKind::from_lua(*kind),
            id: *id,
            count: u64::from(*count),
        })
        .collect();
    let ledger = inventory.spend(ledger, &costs).ok()?;
    snapshot.island.public_data.storage_level = level;
    Some(ledger)
}

pub fn route(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: Cs21012,
) -> Option<Sc21013> {
    let snapshot = ctx.snapshot?;
    let inventory = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    let config = &ctx.gamedata?.island;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        if request.r#type != 0 {
            return Err(());
        }
        let mut snapshot = match &doc.island {
            Some(saved) => Sc21201::decode(saved.snapshot.as_slice()).map_err(|_| ())?,
            None => crate::island::snapshot::initial(commander.0, ctx.gamedata),
        };
        let ledger = upgrade(
            &mut snapshot,
            config,
            &inventory,
            &doc.inventory.clone().unwrap_or_default(),
        )
        .ok_or(())?;
        let saved = crate::island::snapshot::IslandState {
            snapshot: snapshot.encode_to_vec(),
        };
        if !saved.valid(commander.0) {
            return Err(());
        }
        doc.island = Some(saved);
        doc.inventory = Some(ledger);
        Ok(())
    })?;
    Some(Sc21013 {
        ret: u32::from(result.is_err()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn storage_upgrade_uses_next_level_cost_and_respects_maximum() {
        let path = std::env::temp_dir().join(format!("storage-upgrade-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(
            path.join("island_storage_level.json"),
            r#"{"1":{"capacity":40},"2":{"capacity":50,"upgrade_material":[[2,7,3]]}}"#,
        )
        .unwrap();
        let config = crate::island::config::IslandConfig::load(&path).unwrap();
        let mut snapshot = crate::island::snapshot::initial(1, None);
        let inventory = Inventory::default();
        assert!(upgrade(&mut snapshot, &config, &inventory, &Ledger::default()).is_none());
        assert_eq!(snapshot.island.public_data.storage_level, 1);
        let ledger = inventory
            .grant(
                &Ledger::default(),
                &[crate::inventory::ledger::Drop {
                    kind: DropKind::Item,
                    id: 7,
                    count: 3,
                }],
            )
            .unwrap();
        let ledger = upgrade(&mut snapshot, &config, &inventory, &ledger).unwrap();
        assert_eq!(snapshot.island.public_data.storage_level, 2);
        assert_eq!(inventory.effective(&ledger).balance(DropKind::Item, 7), 0);
        assert!(upgrade(&mut snapshot, &config, &inventory, &ledger).is_none());
        std::fs::remove_dir_all(path).unwrap();
    }
}
