use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{
        Cs11705, Cs11710, Cs12406, Cs12408, Cs12410, Cs30016, Cs30018, Iteminfo, Itemmisc, Sc11706,
        Sc11711, Sc12407, Sc12409, Sc12411, Sc15001, Sc30017, Sc30019,
    },
    protocol::{encode_frame, read_frame},
};

#[test]
fn login_restores_love_letter_groups_when_item_count_is_unchanged() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let source = std::fs::read(path).unwrap();
    let mut input = source.as_slice();
    let mut output = Vec::new();
    while let Some(mut frame) = read_frame(&mut input).unwrap() {
        if frame.packet_id == 15001 {
            let mut bag = Sc15001::decode(frame.payload.as_slice()).unwrap();
            bag.item_list.retain(|row| row.id != 44001);
            bag.item_misc_list.retain(|row| row.id != 44001);
            bag.item_list.push(Iteminfo {
                id: 44001,
                count: 1,
            });
            bag.item_misc_list.push(Itemmisc {
                id: 44001,
                data: 10103,
            });
            frame.payload = bag.encode_to_vec();
        }
        output.extend(encode_frame(frame.packet_id, frame.packet_index, &frame.payload).unwrap());
    }
    let dir = crate::support::temp_dir();
    let path = dir.join("letters.frames");
    let state_path = dir.join("letters.json");
    std::fs::write(&path, output).unwrap();
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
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
            "inventory": {},
            "mailbox": {
                "inbox": {}, "archive": {},
                "used_letter_groups": {"44001": {"10103": 1}},
                "received_letter_groups": {"44001": {"10104": 1}}
            }
        })
        .to_string(),
    )
    .unwrap();
    let (_server, _, mut client) = common::launch(&path, &state_path, None);
    common::login(&mut client);
    common::send(&mut client, 11001, 3, &[8, 1]);
    let mut bag = None;
    for _ in 0..64 {
        let frame = read_frame(&mut client).unwrap().unwrap();
        match frame.packet_id {
            15001 => bag = Some(Sc15001::decode(frame.payload.as_slice()).unwrap()),
            11002 => break,
            _ => {}
        }
    }
    let bag = bag.unwrap();
    assert_eq!(
        bag.item_list
            .iter()
            .find(|row| row.id == 44001)
            .unwrap()
            .count,
        1
    );
    assert_eq!(
        bag.item_misc_list
            .iter()
            .filter(|row| row.id == 44001)
            .map(|row| row.data)
            .collect::<Vec<_>>(),
        [10104]
    );
}

#[test]
fn social_screen_data_routes_require_auth_and_return_empty_lists() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (_server, state_path, mut unauthenticated, mut authenticated) =
        common::start(&path, &snapshot);
    let request = Cs12406 { r#type: 0 }.encode_to_vec();
    common::rejection_or_silence(&mut unauthenticated, 12406, &request);
    common::rejection_or_silence(
        &mut unauthenticated,
        11705,
        &Cs11705::default().encode_to_vec(),
    );
    common::rejection_or_silence(
        &mut unauthenticated,
        11710,
        &Cs11710 { r#type: 0 }.encode_to_vec(),
    );
    common::login(&mut authenticated);
    common::rejection_or_silence(
        &mut authenticated,
        12406,
        &Cs12406 { r#type: 1 }.encode_to_vec(),
    );
    common::rejection_or_silence(
        &mut authenticated,
        11705,
        &Cs11705 {
            id_list: vec![1; 31],
        }
        .encode_to_vec(),
    );
    common::rejection_or_silence(
        &mut authenticated,
        11710,
        &Cs11710 { r#type: 1 }.encode_to_vec(),
    );
    common::send(
        &mut authenticated,
        11705,
        70,
        &Cs11705 {
            id_list: vec![1, 2],
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut authenticated).unwrap().unwrap();
    assert_eq!((frame.packet_id, frame.packet_index), (11706, 70));
    assert!(
        Sc11706::decode(frame.payload.as_slice())
            .unwrap()
            .ins_message_list
            .is_empty()
    );
    common::send(
        &mut authenticated,
        11710,
        71,
        &Cs11710 { r#type: 0 }.encode_to_vec(),
    );
    let frame = read_frame(&mut authenticated).unwrap().unwrap();
    assert_eq!((frame.packet_id, frame.packet_index), (11711, 71));
    assert!(
        Sc11711::decode(frame.payload.as_slice())
            .unwrap()
            .groups
            .is_empty()
    );
    common::send(&mut authenticated, 12406, 73, &request);
    let frame = read_frame(&mut authenticated).unwrap().unwrap();
    assert_eq!((frame.packet_id, frame.packet_index), (12407, 73));
    let response = Sc12407::decode(frame.payload.as_slice()).unwrap();
    assert!(response.converted_list.is_empty());
    assert!(response.rewarded_list.is_empty());
    assert!(response.medal_list.is_empty());
    assert!(response.letter_list.is_empty());
    assert!(response.converted_letter_list.is_empty());
    let document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert!(document.get("love_letter").is_none());
    std::fs::remove_file(state_path).unwrap();
}

#[test]
fn missing_repaired_love_letter_body_fails_without_consuming_legacy_item() {
    let Some(source) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let Some(gamedata) = std::env::var_os("SHOKAKU_TEST_GAMEDATA") else {
        eprintln!("skipped: SHOKAKU_TEST_GAMEDATA is not set");
        return;
    };
    let source = std::path::PathBuf::from(source);
    let bytes = std::fs::read(&source).unwrap();
    let mut input = bytes.as_slice();
    let mut output = Vec::new();
    while let Some(mut frame) = read_frame(&mut input).unwrap() {
        if frame.packet_id == 15001 {
            let mut bag = Sc15001::decode(frame.payload.as_slice()).unwrap();
            if let Some(item) = bag.item_list.iter_mut().find(|item| item.id == 44001) {
                item.count += 1;
            } else {
                bag.item_list.push(Iteminfo {
                    id: 44001,
                    count: 1,
                });
            }
            bag.item_misc_list.push(Itemmisc {
                id: 44001,
                data: 10103,
            });
            frame.payload = bag.encode_to_vec();
        }
        output.extend(encode_frame(frame.packet_id, frame.packet_index, &frame.payload).unwrap());
    }
    let id = std::process::id();
    let snapshot_path = std::env::temp_dir().join(format!("shokaku-love-repair-{id}.frames"));
    std::fs::write(&snapshot_path, output).unwrap();
    let snapshot = Snapshot::load(&snapshot_path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let state_path = std::env::temp_dir().join(format!("shokaku-love-repair-state-{id}.json"));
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
            "guild_membership": "not_joined"
        })
        .to_string(),
    )
    .unwrap();
    let (server, _, mut authenticated) = common::launch(
        &snapshot_path,
        &state_path,
        Some(std::path::Path::new(&gamedata)),
    );
    common::login(&mut authenticated);
    common::send(
        &mut authenticated,
        30018,
        80,
        &Cs30018 {
            item_id: 44001,
            year: Some(2022),
            groupid: Some(10103),
        }
        .encode_to_vec(),
    );
    let repair = Sc30019::decode(
        read_frame(&mut authenticated)
            .unwrap()
            .unwrap()
            .payload
            .as_slice(),
    )
    .unwrap();
    assert_eq!(repair.ret, 7);
    common::send(
        &mut authenticated,
        30016,
        81,
        &Cs30016 {
            item_id: 44001,
            groupid: 10103,
        }
        .encode_to_vec(),
    );
    let check = Sc30017::decode(
        read_frame(&mut authenticated)
            .unwrap()
            .unwrap()
            .payload
            .as_slice(),
    )
    .unwrap();
    assert_eq!(check.years, [2022, 2023]);
    let document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert!(document["inventory"].is_null());
    assert!(document["mailbox"].is_null());
    drop(server);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_file(snapshot_path).unwrap();
}

#[test]
fn love_letter_saved_snapshot_is_restored_after_restart() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let mut document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    document["love_letter"] = serde_json::json!({
        "medals": {"42": {"exp": 599, "level": 1}},
        "letters": {"42": [7, 7]},
        "converted_letters": {"42": [7]},
        "converted": [{"item_id": 10, "group_id": 42, "year": 2025}],
        "rewarded": [3]
    });
    crate::support::state::write(&state_path, serde_json::to_vec(&document).unwrap()).unwrap();
    let gamedata = common::gamedata_dir();
    std::fs::write(
        gamedata.join("lover_character_template.json"),
        r#"{"42":{"exp_up":200,"exp_upper_limit":12000}}"#,
    )
    .unwrap();
    let body = "\u{691c}\u{8a3c}\u{7528}\u{306e}\u{672c}\u{6587}";
    std::fs::write(
        gamedata.join("love_letters.json"),
        serde_json::to_vec(&serde_json::json!({"7": body})).unwrap(),
    )
    .unwrap();
    let (server, _, mut authenticated) = common::launch(&path, &state_path, Some(&gamedata));
    common::login(&mut authenticated);
    common::send(
        &mut authenticated,
        12408,
        72,
        &Cs12408 { group_id: 42 }.encode_to_vec(),
    );
    assert_eq!(
        Sc12409::decode(
            read_frame(&mut authenticated)
                .unwrap()
                .unwrap()
                .payload
                .as_slice()
        )
        .unwrap()
        .ret,
        0
    );
    common::send(
        &mut authenticated,
        12408,
        72,
        &Cs12408 { group_id: 42 }.encode_to_vec(),
    );
    assert_ne!(
        Sc12409::decode(
            read_frame(&mut authenticated)
                .unwrap()
                .unwrap()
                .payload
                .as_slice()
        )
        .unwrap()
        .ret,
        0
    );
    drop(server);
    let (server, _, mut authenticated) = common::launch(&path, &state_path, Some(&gamedata));
    common::login(&mut authenticated);
    common::send(
        &mut authenticated,
        12406,
        73,
        &Cs12406 { r#type: 0 }.encode_to_vec(),
    );
    let response = Sc12407::decode(
        read_frame(&mut authenticated)
            .unwrap()
            .unwrap()
            .payload
            .as_slice(),
    )
    .unwrap();
    assert_eq!(response.medal_list[0].exp, 599);
    assert_eq!(response.medal_list[0].level, 2);
    assert_eq!(response.letter_list[0].letter_id_list, [7, 7, 7]);
    assert_eq!(response.converted_letter_list[0].letter_id_list, [7]);
    assert_eq!(response.converted_list[0].year, 2025);
    assert_eq!(response.rewarded_list, [3]);
    common::send(
        &mut authenticated,
        12410,
        74,
        &Cs12410 { letter_id: 7 }.encode_to_vec(),
    );
    let frame = read_frame(&mut authenticated).unwrap().unwrap();
    assert_eq!((frame.packet_id, frame.packet_index), (12411, 74));
    assert_eq!(
        Sc12411::decode(frame.payload.as_slice()).unwrap().content,
        body
    );
    drop(server);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(gamedata).unwrap();
}
