use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};

#[test]
fn world_boss_current_template_is_only_accepted_during_its_jp_period() {
    use shokaku::network::router::{Commander, Ctx, FixedClock};
    use shokaku::player::{gamedata::GameData, state::PlayerState};
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE").map(std::path::PathBuf::from)
    else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let tables = common::gamedata_dir();
    std::fs::write(
        tables.join("world_joint_boss_template.json"),
        r#"{"24":{"meta_id":970710,"state":[[[2026,9,4],[0,0,0]],[[2026,12,10],[23,59,59]]]}}"#,
    )
    .unwrap();
    let data = GameData::load(&tables).unwrap();
    let state = PlayerState::load(
        &state_path,
        Region::Jp,
        snapshot.authenticated_profile(190001).unwrap(),
        snapshot.owned_ship_ids(),
    )
    .unwrap();
    assert!(
        state
            .write(Some(190001), |doc| {
                doc.world_boss
                    .get_or_insert_with(Default::default)
                    .summon_pt = 100;
                Ok::<_, ()>(())
            })
            .unwrap()
            .is_ok()
    );
    let now = 1796007600;
    let ctx = Ctx {
        player_state: Some(&state),
        snapshot: Some(&snapshot),
        grant: None,
        gamedata: Some(&data),
        clock: &FixedClock(now),
    };
    let expired = Ctx {
        clock: &FixedClock(now + 20 * 86_400),
        ..ctx
    };
    let request = Cs34521 { template_id: 24 };
    let commander = Commander(190001);
    let rejected = shokaku::world::boss_activation_and_auto_battle::activate(
        &expired,
        commander,
        request.clone(),
    )
    .unwrap();
    assert_eq!(rejected.result, 1);
    let accepted =
        shokaku::world::boss_activation_and_auto_battle::activate(&ctx, commander, request)
            .unwrap();
    assert_eq!(accepted.result, 0);
    assert_eq!(accepted.boss.unwrap().template_id, 24);
    let info = shokaku::world::boss::route(&ctx, commander, Cs34501 { r#type: 0 }).unwrap();
    assert_eq!(info.summon_pt, 0);
    drop(state);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(tables).unwrap();
}

#[test]
fn world_boss_extra_routes_complete_formation_activation_and_auto_battle() {
    let Some(path) = common::rewrite_fixture_custom(100, 0, false, |commander| {
        commander
            .resource_list
            .retain(|resource| resource.r#type != 2);
        commander
            .resource_list
            .push(Resource { r#type: 2, num: 50 });
    }) else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, _, mut auth) = common::start(&path, &snapshot);
    common::login(&mut auth);

    common::send(&mut auth, 34501, 11, &Cs34501 { r#type: 0 }.encode_to_vec());
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert!(
        Sc34502::decode(response.payload.as_slice())
            .unwrap()
            .self_boss
            .is_none()
    );

    drop(auth);
    drop(server);
    let mut document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    document["world_boss"] = serde_json::json!({"summon_pt_old": 100});
    crate::support::state::write(&state_path, document.to_string()).unwrap();

    let (server, _, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);
    common::send(
        &mut auth,
        34521,
        13,
        &Cs34521 { template_id: 1 }.encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    let activation = Sc34522::decode(response.payload.as_slice()).unwrap();
    assert_eq!(activation.result, 0);
    let boss = activation.boss.unwrap();
    assert_eq!(boss.template_id, 1);
    common::send(
        &mut auth,
        34519,
        12,
        &Cs34519 {
            boss_id: boss.id,
            user_id: 190001,
        }
        .encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(
        Sc34520::decode(response.payload.as_slice()).unwrap().result,
        0
    );

    let ship = *snapshot.owned_ship_ids().iter().next().unwrap();
    common::send(
        &mut auth,
        40001,
        20,
        &Cs40001 {
            system: 50,
            data: boss.id,
            ship_id_list: vec![ship],
            ..Default::default()
        }
        .encode_to_vec(),
    );
    let start = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(Sc40002::decode(start.payload.as_slice()).unwrap().result, 0);
    let finish = Cs40003 {
        system: 50,
        data: boss.id,
        score: Some(1),
        statistics: vec![Statisticsinfo {
            ship_id: ship,
            damage_cause: 10_000,
            ..Default::default()
        }],
        enemy_info: vec![Enemyinfo {
            enemy_id: 1,
            damage_taken: 10_000,
            total_hp: 50_000,
        }],
        ..Default::default()
    };
    for (index, expected) in [(21, 0), (22, 1)] {
        common::send(&mut auth, 40003, index, &finish.encode_to_vec());
        let reply = read_frame(&mut auth).unwrap().unwrap();
        let reply = Sc40004::decode(reply.payload.as_slice()).unwrap();
        assert_eq!(reply.result, expected);
        if expected == 0 {
            assert_eq!(reply.mvp, ship);
            let update = read_frame(&mut auth).unwrap().unwrap();
            assert_eq!(update.packet_id, 34508);
            let hp = Sc34508::decode(update.payload.as_slice()).unwrap();
            assert_eq!((hp.boss_id, hp.hp), (boss.id, 40_000));
        }
    }
    common::send(&mut auth, 34501, 23, &Cs34501 { r#type: 0 }.encode_to_vec());
    let frame = read_frame(&mut auth).unwrap().unwrap();
    let after = Sc34502::decode(frame.payload.as_slice())
        .unwrap()
        .self_boss
        .unwrap();
    assert_eq!((after.hp, after.fight_count), (40_000, 1));
    let begin = Cs40001 {
        system: 50,
        data: boss.id,
        ship_id_list: vec![ship],
        ..Default::default()
    };
    common::send(&mut auth, 40001, 24, &begin.encode_to_vec());
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(Sc40002::decode(frame.payload.as_slice()).unwrap().result, 0);
    let saved: shokaku::player::document::PlayerDocument =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(
        saved
            .world_boss
            .as_ref()
            .unwrap()
            .boss
            .as_ref()
            .unwrap()
            .fight_count,
        2
    );
    let inventory = shokaku::inventory::ledger::Inventory::import_packets(
        snapshot.payload(11003).unwrap(),
        snapshot.payload(15001).unwrap(),
    )
    .unwrap();
    assert_eq!(
        inventory
            .effective(&saved.inventory.unwrap())
            .balance(shokaku::inventory::ledger::DropKind::Resource, 2),
        10
    );
    let mut retry = finish;
    retry.enemy_info[0].damage_taken = 0;
    common::send(&mut auth, 40003, 25, &retry.encode_to_vec());
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(Sc40004::decode(frame.payload.as_slice()).unwrap().result, 0);
    assert_eq!(read_frame(&mut auth).unwrap().unwrap().packet_id, 34508);
    common::send(&mut auth, 40001, 26, &begin.encode_to_vec());
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_ne!(Sc40002::decode(frame.payload.as_slice()).unwrap().result, 0);

    drop(auth);
    drop(server);
    let mut doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    doc["world_boss"]["boss"]["fight_count"] = serde_json::json!(8);
    doc.as_object_mut().unwrap().remove("inventory");
    crate::support::state::write(&state_path, doc.to_string()).unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);
    common::send(
        &mut auth,
        34523,
        14,
        &Cs34523 { boss_id: boss.id }.encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    let started = Sc34524::decode(response.payload.as_slice()).unwrap();
    assert_eq!(started.result, 0);
    assert!(started.auto_fight_finish_time > 0);
    let doc: shokaku::player::document::PlayerDocument =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    use shokaku::inventory::ledger::{DropKind, Inventory};
    let inventory = Inventory::import_packets(
        snapshot.payload(11003).unwrap(),
        snapshot.payload(15001).unwrap(),
    )
    .unwrap();
    let initial = inventory
        .effective(&Default::default())
        .balance(DropKind::Resource, 2);
    assert_eq!(
        inventory
            .effective(&doc.inventory.unwrap())
            .balance(DropKind::Resource, 2),
        initial - 20
    );

    drop(auth);
    drop(server);
    crate::support::state::write(&state_path, {
        let mut document: serde_json::Value =
            serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
        document["world_boss"]["auto_fight_finish_time"] = serde_json::json!(1);
        document.to_string()
    })
    .unwrap();
    let (_server, _, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);

    common::send(
        &mut auth,
        34525,
        15,
        &Cs34525 { boss_id: boss.id }.encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    let stopped = Sc34526::decode(response.payload.as_slice()).unwrap();
    assert_eq!(stopped.result, 0);
    assert_eq!(stopped.count, 4);
    assert_eq!(stopped.damage, 40_000);
    assert_eq!(stopped.oil, 20);

    common::send(&mut auth, 34501, 16, &Cs34501 { r#type: 0 }.encode_to_vec());
    let response = read_frame(&mut auth).unwrap().unwrap();
    let boss = Sc34502::decode(response.payload.as_slice())
        .unwrap()
        .self_boss
        .unwrap();
    assert_eq!(boss.hp, 0);
    assert_eq!(boss.fight_count, 12);
    assert!(boss.kill_time > 0);
    common::send(
        &mut auth,
        34511,
        24,
        &Cs34511 { boss_id: boss.id }.encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(Sc34512::decode(frame.payload.as_slice()).unwrap().result, 0);
    drop(auth);
    std::fs::remove_file(state_path).unwrap();
}
