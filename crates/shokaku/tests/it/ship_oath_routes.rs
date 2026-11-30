use crate::common;
use prost::Message;
use shokaku::{
    inventory::ledger::{Delta, DropKind},
    login::{Region, roster::Roster, snapshot::Snapshot},
    network::router::{Commander, Ctx, FixedClock},
    player::gamedata::GameData,
    player::state::PlayerState,
    proto::Cs12032,
    ship::grant::{self as ship_grant, GrantConfig},
    ship::oath as ship_oath,
};
use std::fs;

#[test]
fn oath_phantom_and_shared_skin_ownership_survive_reload() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let dir = crate::support::temp_dir().join(format!("oath-data-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    for (name, value) in [
        ("gameset", "{}"),
        ("item_data_statistics", "{}"),
        (
            "ship_data_statistics",
            r#"{"10":{"name":"A","nationality":1}}"#,
        ),
        (
            "ship_data_template",
            r#"{"10":{"group_type":1,"star":1,"strengthen_id":1,"energy":150}}"#,
        ),
        ("ship_data_group", r#"{"1":{"group_type":1}}"#),
        (
            "ship_data_strengthen",
            r#"{"1":{"durability":[0,0,0,0,0],"level_exp":[0,0,0,0,0]}}"#,
        ),
        ("skill_data_template", "{}"),
        (
            "ship_skin_template",
            r#"{"77":{"ship_group":2,"name":"Shared","skin_type":0}}"#,
        ),
        ("ship_level", r#"{"125":{"level":125}}"#),
        ("intimacy_template", r#"{"7":{"upper_bound":20000}}"#),
    ] {
        fs::write(dir.join(format!("{name}.json")), value).unwrap();
    }
    let data = GameData::load(&dir).unwrap();
    let config = GrantConfig {
        oath: false,
        id_offset: 3_000_000,
        ..Default::default()
    };
    let mut grant = ship_grant::build(&data, &config).unwrap();
    grant.ships[0].strength_list = vec![shokaku::proto::StrengthInfo { id: 30, exp: 0 }];
    grant.ships[0].intimacy = 9999;
    fs::write(
        dir.join("ship_data_group.json"),
        r#"{"1":{"group_type":1,"handbook_type":2,"share_group_id":[2]}}"#,
    )
    .unwrap();
    let data = GameData::load(&dir).unwrap();
    let id = grant.ships[0].id;
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let state = PlayerState::load(
        &state_path,
        Region::Jp,
        snapshot.authenticated_profile(190001).unwrap(),
        snapshot.owned_ship_ids(),
    )
    .unwrap();
    state
        .write(Some(190001), |doc| {
            doc.ship_skins.insert(
                id,
                shokaku::player::document::ShipSkin {
                    skin_id: 77,
                    skin_shadow: 0,
                },
            );
            doc.backyard = Some(shokaku::backyard::dorm_state::BackyardState {
                ship_intimacy: [(id, 10000)].into(),
                ..Default::default()
            });
            doc.inventory
                .get_or_insert_with(Default::default)
                .deltas
                .push(Delta {
                    kind: DropKind::Item,
                    id: 15006,
                    amount: 1,
                });
            Ok::<_, ()>(())
        })
        .unwrap()
        .ok()
        .unwrap();
    let clock = FixedClock(1700000000);
    let ctx = Ctx {
        player_state: Some(&state),
        grant: Some(&grant),
        snapshot: Some(&snapshot),
        gamedata: Some(&data),
        clock: &clock,
    };
    let mut session = shokaku::network::session::Session::new("127.0.0.1:1".parse().unwrap());
    session.authenticated = Some(190001);
    let frame = shokaku::protocol::Frame {
        marker: 0,
        packet_id: 12212,
        packet_index: 1,
        payload: shokaku::proto::Cs12212 {
            ship_id_list: vec![id, id, u32::MAX],
        }
        .encode_to_vec(),
    };
    let response = shokaku::network::routes::router()
        .dispatch(&ctx, &session, &frame)
        .unwrap();
    let response = shokaku::proto::Sc12213::decode(response.payload.as_slice()).unwrap();
    assert_eq!(
        response.ship_count_list,
        vec![shokaku::proto::Kvdata { key: id, value: 0 }]
    );
    let shared_skin = shokaku::protocol::Frame {
        marker: 0,
        packet_id: 12202,
        packet_index: 1,
        payload: shokaku::proto::Cs12202 {
            ship_id: id,
            skin_id: 77,
            skin_shadow: 0,
        }
        .encode_to_vec(),
    };
    let response = shokaku::network::routes::router()
        .dispatch(&ctx, &session, &shared_skin)
        .unwrap();
    assert_eq!(
        shokaku::proto::Sc12203::decode(response.payload.as_slice())
            .unwrap()
            .result,
        1
    );
    let mut owned_grant = grant.clone();
    owned_grant.skins.push((77, 1700000001));
    let ctx = Ctx {
        grant: Some(&owned_grant),
        ..ctx
    };
    let response = shokaku::network::routes::router()
        .dispatch(&ctx, &session, &shared_skin)
        .unwrap();
    assert_eq!(
        shokaku::proto::Sc12203::decode(response.payload.as_slice())
            .unwrap()
            .result,
        0
    );
    let expired_clock = FixedClock(1700000001);
    let expired_ctx = Ctx {
        clock: &expired_clock,
        ..ctx
    };
    let response = shokaku::network::routes::router()
        .dispatch(&expired_ctx, &session, &shared_skin)
        .unwrap();
    assert_eq!(
        shokaku::proto::Sc12203::decode(response.payload.as_slice())
            .unwrap()
            .result,
        1
    );
    let reply = ship_oath::route(&ctx, Commander(190001), Cs12032 { ship_id: id }).unwrap();
    assert_eq!((reply.result, reply.time), (0, 1700000000));
    for shadow in [1, 2, 4] {
        let response = shokaku::ship::phantom::route(
            &ctx,
            Commander(190001),
            shokaku::proto::Cs12210 {
                ship_id: id,
                skin_shadow_id: shadow,
            },
        )
        .unwrap();
        assert_eq!(response.result, 0);
    }
    let mut undeveloped_grant = grant.clone();
    undeveloped_grant.ships[0].strength_list.clear();
    state
        .write(Some(190001), |doc| {
            doc.ship_shadows.get_mut(&id).unwrap().remove(&2);
            doc.technology_research =
                Some(shokaku::fleet::technology_start::TechnologyResearchState {
                    blueprint_ship: Some(undeveloped_grant.ships[0].encode_to_vec()),
                    blueprint_level: 30,
                    ..Default::default()
                });
            Ok::<_, ()>(())
        })
        .unwrap()
        .ok()
        .unwrap();
    let updated_ctx = Ctx {
        grant: Some(&undeveloped_grant),
        ..ctx
    };
    assert_eq!(
        shokaku::ship::phantom::route(
            &updated_ctx,
            Commander(190001),
            shokaku::proto::Cs12210 {
                ship_id: id,
                skin_shadow_id: 2,
            },
        )
        .unwrap()
        .result,
        0
    );
    for shadow in [1, 4, 0] {
        let frame = shokaku::protocol::Frame {
            marker: 0,
            packet_id: 12202,
            packet_index: 1,
            payload: shokaku::proto::Cs12202 {
                ship_id: id,
                skin_id: 0,
                skin_shadow: shadow,
            }
            .encode_to_vec(),
        };
        let response = shokaku::network::routes::router()
            .dispatch(&ctx, &session, &frame)
            .unwrap();
        assert_eq!(
            shokaku::proto::Sc12203::decode(response.payload.as_slice())
                .unwrap()
                .result,
            0
        );
    }
    state
        .read(Some(190001), |doc| {
            assert_eq!(doc.ship_shadow_skins[&id].len(), 2);
            assert_eq!(doc.ship_skins[&id].skin_shadow, 0);
        })
        .unwrap();
    state
        .read(Some(190001), |doc| {
            let ship = Roster::new(&snapshot, Some(&grant), doc).ship(id).unwrap();
            assert!(ship.proposed && ship.effective_locked);
            assert!(
                ship.owned_phantoms.contains(&1)
                    && ship.owned_phantoms.contains(&2)
                    && ship.owned_phantoms.contains(&4)
            );
            assert_eq!(ship.oath_time, Some(1700000000));
            assert_eq!(doc.oath_ship, Some(id));
            assert_eq!(
                doc.inventory
                    .as_ref()
                    .unwrap()
                    .deltas
                    .iter()
                    .filter(|d| d.id == 15006)
                    .map(|d| d.amount)
                    .sum::<i64>(),
                0
            );
        })
        .unwrap();
    drop(state);
    let state = PlayerState::load(
        &state_path,
        Region::Jp,
        snapshot.authenticated_profile(190001).unwrap(),
        snapshot.owned_ship_ids(),
    )
    .unwrap();
    assert_eq!(
        state
            .read(Some(190001), |doc| doc.ship_oaths.get(&id).copied())
            .unwrap(),
        Some(1700000000)
    );
    assert_eq!(
        state
            .read(Some(190001), |doc| doc.ship_shadows.get(&id).cloned())
            .unwrap()
            .unwrap(),
        [1, 2, 4].into()
    );
    assert_eq!(
        state
            .read(Some(190001), |doc| doc.ship_shadow_skins.get(&id).cloned())
            .unwrap()
            .unwrap(),
        [(1, 0), (4, 0)].into()
    );
    drop(state);
    fs::remove_file(state_path).unwrap();
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn phantom_victories_progress_and_unlock_survive_reload() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let dir =
        crate::support::temp_dir().join(format!("phantom-victory-data-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    for (name, value) in [
        ("gameset", "{}"),
        ("item_data_statistics", "{}"),
        (
            "ship_data_statistics",
            r#"{"10":{"name":"A","nationality":1}}"#,
        ),
        (
            "ship_data_template",
            r#"{"10":{"group_type":1,"star":1,"strengthen_id":1,"energy":150}}"#,
        ),
        ("ship_data_group", r#"{"1":{"group_type":1}}"#),
        (
            "ship_data_strengthen",
            r#"{"1":{"durability":[0,0,0,0,0],"level_exp":[0,0,0,0,0]}}"#,
        ),
        ("skill_data_template", "{}"),
        ("ship_skin_template", "{}"),
        ("ship_level", r#"{"125":{"level":125}}"#),
        ("intimacy_template", r#"{"7":{"upper_bound":20000}}"#),
    ] {
        fs::write(dir.join(format!("{name}.json")), value).unwrap();
    }
    let data = GameData::load(&dir).unwrap();
    let grant = ship_grant::build(
        &data,
        &GrantConfig {
            id_offset: 3_000_000,
            ..Default::default()
        },
    )
    .unwrap();
    let id = grant.ships[0].id;
    fs::write(
        dir.join("ship_data_group.json"),
        r#"{"1":{"group_type":1,"handbook_type":2}}"#,
    )
    .unwrap();
    let data = GameData::load(&dir).unwrap();
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let state = PlayerState::load(
        &state_path,
        Region::Jp,
        snapshot.authenticated_profile(190001).unwrap(),
        snapshot.owned_ship_ids(),
    )
    .unwrap();
    let clock = FixedClock(1700000000);
    let ctx = Ctx {
        player_state: Some(&state),
        grant: Some(&grant),
        snapshot: Some(&snapshot),
        gamedata: Some(&data),
        clock: &clock,
    };
    let finish = |score| {
        shokaku::chapter::battle_packets::battle_finish(
            &ctx,
            Commander(190001),
            shokaku::proto::Cs40003 {
                score: Some(score),
                statistics: vec![shokaku::proto::Statisticsinfo {
                    ship_id: id,
                    ..Default::default()
                }],
                ..Default::default()
            },
        )
        .unwrap()
    };
    finish(1);
    for _ in 0..200 {
        finish(2);
    }
    let mut session = shokaku::network::session::Session::new("127.0.0.1:1".parse().unwrap());
    session.authenticated = Some(190001);
    let frame = shokaku::protocol::Frame {
        marker: 0,
        packet_id: 12212,
        packet_index: 1,
        payload: shokaku::proto::Cs12212 {
            ship_id_list: vec![id],
        }
        .encode_to_vec(),
    };
    let response = shokaku::network::routes::router()
        .dispatch(&ctx, &session, &frame)
        .unwrap();
    assert_eq!(
        shokaku::proto::Sc12213::decode(response.payload.as_slice())
            .unwrap()
            .ship_count_list,
        vec![shokaku::proto::Kvdata {
            key: id,
            value: 200
        }]
    );
    assert_eq!(
        shokaku::ship::phantom::route(
            &ctx,
            Commander(190001),
            shokaku::proto::Cs12210 {
                ship_id: id,
                skin_shadow_id: 3
            }
        )
        .unwrap()
        .result,
        0
    );
    drop(state);
    let state = PlayerState::load(
        &state_path,
        Region::Jp,
        snapshot.authenticated_profile(190001).unwrap(),
        snapshot.owned_ship_ids(),
    )
    .unwrap();
    state
        .read(Some(190001), |doc| {
            assert_eq!(doc.phantom_victories.get(&id), Some(&200));
            assert!(doc.ship_shadows[&id].contains(&3));
        })
        .unwrap();
    drop(state);
    fs::remove_file(state_path).unwrap();
    fs::remove_dir_all(dir).unwrap();
}
