use crate::common;

use argon2::PasswordHasher;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    player::document::PlayerDocument,
    proto::{Cs25026, Cs25034, Sc25001, Sc25027, Sc25035},
    protocol::{Frame, read_frame},
};

#[test]
fn binary_rejects_overlarge_meowfficer_state_before_listening() {
    let Some(snapshot_path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let snapshot_path = std::path::PathBuf::from(snapshot_path);
    let snapshot = Snapshot::load(&snapshot_path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let state_path = crate::support::temp_dir().join(format!(
        "shokaku-meowfficer-invalid-{}-{}.json",
        std::process::id(),
        profile.commander_id
    ));
    let commanders: serde_json::Map<String, serde_json::Value> = (1..=401)
        .map(|id| {
            (
                id.to_string(),
                serde_json::json!({ "template_id": 1, "level": 1, "exp": 0, "is_locked": 0,
                    "ability": [], "ability_origin": [], "ability_time": 0, "skill": [],
                    "used_pt": 0, "name": "", "rename_time": 0,
                    "home_clean_time": null, "home_play_time": null, "home_feed_time": null }),
            )
        })
        .collect();
    crate::support::state::write(
        &state_path,
        serde_json::json!({
            "region": "JP", "account_id": 190001, "commander_id": profile.commander_id,
            "exercise": { "score": 0, "rank": 0, "fight_count": 5, "fight_count_reset_time": 0,
                "flash_target_count": 3, "vanguard_ship_id_list": [], "main_ship_id_list": [], "target_list": [] },
            "guild_membership": "not_joined",
            "meowfficer": { "commanders": commanders }
        })
        .to_string(),
    )
    .unwrap();
    let salt = argon2::password_hash::SaltString::encode_b64(b"meowfficer-startup-test").unwrap();
    let password_hash = argon2::Argon2::default()
        .hash_password(b"test-account-password", &salt)
        .unwrap()
        .to_string();
    let mut child = crate::support::Server(
        crate::support::server_command()
            .arg("127.0.0.1:0")
            .arg("JP")
            .env("SHOKAKU_LOCAL_ACCOUNT", "player")
            .env("SHOKAKU_LOCAL_PASSWORD_HASH", password_hash)
            .env("SHOKAKU_LOCAL_ACCOUNT_ID", "190001")
            .env("SHOKAKU_LOGIN_SNAPSHOT", &snapshot_path)
            .env("SHOKAKU_PLAYER_STATE", &state_path)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap(),
    );
    let status = (0..100).find_map(|_| match child.0.try_wait().unwrap() {
        Some(status) => Some(status),
        None => {
            std::thread::sleep(std::time::Duration::from_millis(20));
            None
        }
    });
    if status.is_none() {
        let _ = child.0.kill();
        let _ = child.0.wait();
    }
    assert!(status.is_some_and(|status| !status.success()));
    std::fs::remove_file(state_path).unwrap();
}

#[test]
fn projection_keeps_snapshot_commander_frame_without_override() {
    let Some(snapshot_path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let snapshot_path = std::path::PathBuf::from(snapshot_path);
    let snapshot = Snapshot::load(&snapshot_path, Region::Jp, 190001).unwrap();
    let request = Frame {
        packet_id: 11001,
        packet_index: 99,
        marker: 0,
        payload: vec![8, 1],
    };
    let projected = shokaku::login::projection::project(
        &snapshot,
        190001,
        &request,
        &PlayerDocument::default(),
        1_800_000_000,
    )
    .unwrap();
    let mut projected_bytes = projected.as_slice();
    let mut projected_payload = None;
    while let Some(frame) = read_frame(&mut projected_bytes).unwrap() {
        if frame.packet_id == 25001 {
            projected_payload = Some(frame.payload);
            break;
        }
    }
    let fixture = std::fs::read(snapshot_path).unwrap();
    let mut fixture = fixture.as_slice();
    let mut original_payload = None;
    while let Some(frame) = read_frame(&mut fixture).unwrap() {
        if frame.packet_id == 25001 {
            original_payload = Some(frame.payload);
            break;
        }
    }
    assert_eq!(projected_payload.unwrap(), original_payload.unwrap());
}

#[test]
fn binary_serves_commander_home_boxes_and_login_state() {
    let Some(snapshot_path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let snapshot_path = std::path::PathBuf::from(snapshot_path);
    let snapshot = Snapshot::load(&snapshot_path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let state_path = crate::support::temp_dir().join(format!(
        "shokaku-meowfficer-{}-{}.json",
        std::process::id(),
        profile.commander_id
    ));
    crate::support::state::write(
        &state_path,
        serde_json::json!({
            "region": "JP",
            "account_id": 190001,
            "commander_id": profile.commander_id,
            "exercise": {
                "score": 0, "rank": 0, "fight_count": 5, "fight_count_reset_time": 0,
                "flash_target_count": 3, "vanguard_ship_id_list": [], "main_ship_id_list": [], "target_list": []
            },
            "guild_membership": "not_joined",
            "meowfficer": {
                "commanders": {"7001": {
                    "template_id": 1001, "level": 2, "exp": 3, "is_locked": 0,
                    "ability": [], "ability_origin": [], "ability_time": 0, "skill": [],
                    "used_pt": 0, "name": "test cat", "rename_time": 0,
                    "home_clean_time": null, "home_play_time": null, "home_feed_time": null
                }},
                "boxes": [{"id": 1, "pool_id": 2, "finish_time": 30, "begin_time": 20}],
                "usage_count": 4,
                "presets": [],
                "home": null
            }
        })
        .to_string(),
    )
    .unwrap();
    let (server, mut unauthenticated, mut client) =
        common::launch(&snapshot_path, &state_path, None);
    common::login(&mut client);

    common::send(&mut client, 11001, 4, &[8, 1]);
    let mut login_sync = None;
    loop {
        let frame = read_frame(&mut client).unwrap().unwrap();
        if frame.packet_id == 25001 {
            login_sync = Some(Sc25001::decode(frame.payload.as_slice()).unwrap());
        }
        if frame.packet_id == 11002 {
            break;
        }
    }
    let login_sync = login_sync.expect("login sync contains SC_25001");
    assert_eq!(login_sync.commanders.len(), 1);
    assert_eq!(login_sync.commanders[0].id, 7001);
    assert_eq!(login_sync.commanders[0].name, "test cat");
    assert_eq!(login_sync.usage_count, 4);
    assert_eq!(login_sync.r#box.len(), 1);
    assert_eq!(login_sync.r#box[0].id, 1);

    let unauthenticated_request = Frame {
        packet_id: 25026,
        packet_index: 5,
        marker: 0,
        payload: Cs25026 { r#type: 0 }.encode_to_vec(),
    };
    common::rejection_or_silence(
        &mut unauthenticated,
        25026,
        &unauthenticated_request.payload,
    );

    common::send(
        &mut client,
        25026,
        6,
        &Cs25026 { r#type: 0 }.encode_to_vec(),
    );
    let home_frame = read_frame(&mut client).unwrap().unwrap();
    assert_eq!((home_frame.packet_id, home_frame.packet_index), (25027, 6));
    let home = Sc25027::decode(home_frame.payload.as_slice()).unwrap();
    assert_eq!(
        (home.level, home.exp, home.clean, home.slots.len()),
        (0, 0, 0, 8)
    );

    common::send(
        &mut client,
        25034,
        7,
        &Cs25034 { r#type: 0 }.encode_to_vec(),
    );
    let boxes_frame = read_frame(&mut client).unwrap().unwrap();
    assert_eq!(
        (boxes_frame.packet_id, boxes_frame.packet_index),
        (25035, 7)
    );
    let boxes = Sc25035::decode(boxes_frame.payload.as_slice()).unwrap();
    assert_eq!(boxes.box_list.len(), 10);
    assert_eq!(boxes.box_list[0].pool_id, 2);

    common::rejection_or_silence(&mut client, 25034, &Cs25034 { r#type: 1 }.encode_to_vec());

    drop(server);
    let _ = std::fs::remove_file(state_path);
}

#[test]
fn quick_finish_route_consumes_tools_and_refreshes_boxes() {
    use shokaku::{
        inventory::ledger::{DropKind, Inventory},
        proto::{Cs15002, Cs25037, Sc15003, Sc25038},
    };
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let gamedata = std::env::var_os("SHOKAKU_TEST_GAMEDATA").map(std::path::PathBuf::from);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let inventory = Inventory::import_packets(
        snapshot.payload(11003).unwrap(),
        snapshot.payload(15001).unwrap(),
    )
    .unwrap();
    let base = inventory.balance(DropKind::Item, 20010) as i64;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as u32;
    let state_path = crate::support::temp_dir().join(format!(
        "shokaku-quick-{}-{}.json",
        std::process::id(),
        profile.commander_id
    ));
    crate::support::state::write(&state_path, serde_json::json!({
        "region":"JP", "account_id":190001, "commander_id":profile.commander_id,
        "exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},
        "guild_membership":"not_joined", "inventory":{"deltas":[{"kind":"Item","id":20010,"amount":(if gamedata.is_some() { 3 } else { 2 })-base}]},
        "meowfficer":{"boxes":[{"id":1,"pool_id":1,"begin_time":now-10,"finish_time":now+(if gamedata.is_some() { 4800 } else { 3600 })}]}
    }).to_string()).unwrap();
    let (server, _, mut client) = common::launch(&path, &state_path, gamedata.as_deref());
    common::login(&mut client);
    if gamedata.is_some() {
        let mut single = Cs15002 {
            id: 20010,
            count: 1,
            arg: vec![2],
        };
        common::send(&mut client, 15002, 6, &single.encode_to_vec());
        let frame = read_frame(&mut client).unwrap().unwrap();
        assert_eq!(frame.packet_id, 15003);
        assert_ne!(Sc15003::decode(frame.payload.as_slice()).unwrap().result, 0);
        single.arg[0] = 1;
        common::send(&mut client, 15002, 7, &single.encode_to_vec());
        let frame = read_frame(&mut client).unwrap().unwrap();
        assert_eq!(frame.packet_id, 15003);
        let response = Sc15003::decode(frame.payload.as_slice()).unwrap();
        assert_eq!(response.result, 0);
        assert!(response.drop_list.is_empty());
    }
    let req = [8, 2, 16, 0, 24, 1];
    let counts = Cs25037::decode(req.as_slice()).unwrap();
    assert_eq!(
        (counts.item_cnt, counts.affect_cnt, counts.finish_cnt),
        (2, 1, 0)
    );
    common::send(&mut client, 25037, 8, &req);
    let frame = read_frame(&mut client).unwrap().unwrap();
    assert_eq!(frame.packet_id, 25038);
    assert_eq!(Sc25038::decode(frame.payload.as_slice()).unwrap().result, 0);
    common::send(
        &mut client,
        25034,
        9,
        &Cs25034 { r#type: 0 }.encode_to_vec(),
    );
    let frame = read_frame(&mut client).unwrap().unwrap();
    assert_eq!(
        Sc25035::decode(frame.payload.as_slice()).unwrap().box_list[0].finish_time,
        now + 1200
    );
    common::send(&mut client, 25037, 10, &req);
    let frame = read_frame(&mut client).unwrap().unwrap();
    assert_eq!(Sc25038::decode(frame.payload.as_slice()).unwrap().result, 1);
    drop(server);
    std::fs::remove_file(state_path).unwrap();
}
