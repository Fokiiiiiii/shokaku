use crate::{
    inventory::ledger::{Cost, DropKind, Inventory, Ledger},
    network::router::{Commander, Ctx},
    packet::Packet,
    player::document::MeowfficerState,
    proto::{Cs25012, Sc25013},
};
#[cfg(test)]
use {crate::proto::Sc11003, prost::Message};

const TALENT_LIMIT: usize = 5;

pub struct Learn;
impl Packet for Learn {
    const REQUEST: u16 = 25012;
    const RESPONSE: u16 = 25013;
    type Request = Cs25012;
    type Response = Sc25013;
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, req: Cs25012) -> Option<Sc25013> {
    let state = ctx.player_state?;
    let data = ctx.gamedata?;
    let Some(talent) = data.commander_ability(req.targetid) else {
        return Some(Sc25013 { result: 1 });
    };
    let snapshot = ctx.snapshot?;
    if req.commanderid == 0 || req.targetid == 0 {
        return Some(Sc25013 { result: 1 });
    }
    let inventory = Inventory::starting(snapshot)?;
    let mut result = 1;
    let written = state.write(Some(commander.0), |doc| {
        let Some(cats) = doc.meowfficer.as_mut() else {
            return Err(());
        };
        let Some(cat) = cats.commanders.get_mut(&req.commanderid) else {
            return Err(());
        };
        let points = cat.level / 5;
        if points <= cat.used_pt
            || !cat.talent_choices.contains(&req.targetid)
            || cat.ability.contains(&req.targetid)
        {
            return Err(());
        }
        if req.replaceid != 0 && !cat.ability.contains(&req.replaceid) {
            return Err(());
        }
        let upgrade = cat.ability.iter().any(|id| {
            data.commander_ability(*id)
                .is_some_and(|old| old.group_id == talent.group_id)
        });
        if cat.ability.len() >= TALENT_LIMIT && req.replaceid == 0 && !upgrade {
            return Err(());
        }
        let ledger = doc.inventory.get_or_insert_with(Ledger::default);
        let updated = if talent.cost == 0 {
            ledger.clone()
        } else {
            inventory
                .spend(
                    ledger,
                    &[Cost {
                        kind: DropKind::Resource,
                        id: 1,
                        count: u64::from(talent.cost),
                    }],
                )
                .map_err(|_| ())?
        };
        cat.ability.retain(|id| {
            *id != req.replaceid
                && !data
                    .commander_ability(*id)
                    .is_some_and(|old| old.group_id == talent.group_id)
        });
        cat.ability.push(req.targetid);
        cat.used_pt = cat.used_pt.saturating_add(1);
        cat.talent_choices.clear();
        *ledger = updated;
        Ok(())
    });
    if let Some(Ok(())) = written {
        result = 0;
    }
    Some(Sc25013 { result })
}

pub fn empty_state() -> MeowfficerState {
    MeowfficerState::default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        login::{Region, snapshot::Snapshot},
        network::router::FixedClock,
        player::{
            commander_lookup::AuthenticatedProfile, document::PlayerDocument, gamedata::GameData,
            state::PlayerState,
        },
    };

    #[test]
    #[ignore = "needs SHOKAKU_TEST_SHOP_STATE, SHOKAKU_TEST_SHOP_SNAPSHOT and SHOKAKU_TEST_GAMEDATA"]
    fn talent_offers_and_learning_against_state_copy() {
        let state_path = std::env::var_os("SHOKAKU_TEST_SHOP_STATE")
            .expect("SHOKAKU_TEST_SHOP_STATE is not set");
        let snapshot_path = std::env::var_os("SHOKAKU_TEST_SHOP_SNAPSHOT")
            .expect("SHOKAKU_TEST_SHOP_SNAPSHOT is not set");
        let data_path =
            std::env::var_os("SHOKAKU_TEST_GAMEDATA").expect("SHOKAKU_TEST_GAMEDATA is not set");
        let raw = std::fs::read(&state_path).unwrap();
        let baseline: PlayerDocument = serde_json::from_slice(&raw).unwrap();
        let snapshot = Snapshot::load(snapshot_path, Region::Jp, baseline.account_id).unwrap();
        let data = GameData::load(data_path).unwrap();
        let player = proto_player(&snapshot);
        let path = std::path::PathBuf::from(state_path)
            .with_file_name(format!("verify-meowfficer-{}.json", std::process::id()));
        struct Remove(std::path::PathBuf);
        impl Drop for Remove {
            fn drop(&mut self) {
                let _ = std::fs::remove_file(&self.0);
            }
        }
        let _remove = Remove(path.clone());
        std::fs::write(&path, raw).unwrap();
        let profile = AuthenticatedProfile {
            account_id: baseline.account_id,
            commander_id: baseline.commander_id,
            level: player.level,
        };
        let state =
            PlayerState::load(&path, Region::Jp, profile, snapshot.owned_ship_ids()).unwrap();
        let ctx = Ctx {
            player_state: Some(&state),
            grant: None,
            snapshot: Some(&snapshot),
            gamedata: Some(&data),
            clock: &FixedClock(1_795_854_300),
        };
        let commander = Commander(baseline.account_id);
        let mut success = 0;
        let mut no_points = 0;
        for (id, cat) in baseline.meowfficer.unwrap().commanders {
            let choices = crate::meowfficer::upgrade::talent_route(
                &ctx,
                commander,
                crate::proto::Cs25010 { commanderid: id },
            )
            .unwrap();
            if cat.used_pt >= cat.level / 5 {
                assert_ne!(choices.result, 0);
                no_points += 1;
                continue;
            }
            assert_eq!(choices.result, 0);
            assert!(!choices.abilityid.is_empty());
            assert!(
                choices
                    .abilityid
                    .iter()
                    .all(|id| data.commander_ability(*id).is_some())
            );
            let targetid = choices.abilityid[0];
            let target = data.commander_ability(targetid).unwrap();
            let upgrades = cat.ability.iter().any(|old| {
                data.commander_ability(*old)
                    .is_some_and(|old| old.group_id == target.group_id)
            });
            let replaceid = if !upgrades && cat.ability.len() >= TALENT_LIMIT {
                cat.ability[0]
            } else {
                0
            };
            assert_eq!(
                route(
                    &ctx,
                    commander,
                    Cs25012 {
                        commanderid: id,
                        targetid,
                        replaceid
                    }
                )
                .unwrap()
                .result,
                0
            );
            success += 1;
        }
        assert!(success > 0);
        eprintln!("meowfficer talent checks: {success} learned, {no_points} lacked points");
    }

    fn proto_player(snapshot: &Snapshot) -> Sc11003 {
        Sc11003::decode(snapshot.payload(11003).unwrap()).unwrap()
    }
}
