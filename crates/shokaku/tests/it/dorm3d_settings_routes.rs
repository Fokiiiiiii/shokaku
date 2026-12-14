use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{
        ApartmentIns, ApartmentShip, CommInfo, Cs28013, Cs28019, Cs28032, Cs28034, Cs28036,
        Sc28000, Sc28014, Sc28020, Sc28033, Sc28035, Sc28037,
    },
    protocol::{encode_frame, read_frame},
};
use std::{fs, io::Cursor, path::PathBuf};

fn write_snapshot_without_room(source: &std::path::Path, output: &std::path::Path, room_id: u32) {
    let bytes = fs::read(source).unwrap();
    let mut input = Cursor::new(bytes);
    let mut rewritten = Vec::new();
    while let Some(mut frame) = read_frame(&mut input).unwrap() {
        if frame.packet_id == 28000 {
            let mut snapshot = Sc28000::decode(frame.payload.as_slice()).unwrap();
            snapshot.rooms.retain(|room| room.id != room_id);
            frame.payload = snapshot.encode_to_vec();
        }
        rewritten
            .extend(encode_frame(frame.packet_id, frame.packet_index, &frame.payload).unwrap());
    }
    fs::write(output, rewritten).unwrap();
}

#[test]
fn dorm3d_settings_persist_and_reject_unavailable_values() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = PathBuf::from(path);
    let source_snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let profile = source_snapshot.authenticated_profile(190001).unwrap();
    let root =
        crate::support::temp_dir().join(format!("shokaku-dorm-settings-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let state_path = root.join("state.json");
    let filtered_snapshot_path = root.join("snapshot.bin");
    write_snapshot_without_room(&path, &filtered_snapshot_path, 4);
    let snapshot = Snapshot::load(&filtered_snapshot_path, Region::Jp, 190001).unwrap();
    assert!(
        !snapshot
            .frame(28000)
            .and_then(|frame| Sc28000::decode(frame.payload.as_slice()).ok())
            .is_some_and(|dorm| dorm.rooms.iter().any(|room| room.id == 4))
    );
    let data_path = root.join("data");
    fs::create_dir_all(&data_path).unwrap();
    for (name, data) in [
        ("gameset.json", "{}"),
        ("ship_data_statistics.json", "{}"),
        ("ship_skin_template.json", "{}"),
        ("item_data_statistics.json", "{}"),
        (
            "dorm3d_dorm_template.json",
            r#"{"20220":{"skin_model":202201}}"#,
        ),
        (
            "dorm3d_rooms.json",
            r#"{"4":{"character_pay":[20220],"invite_cost":[[20220,270110]]}}"#,
        ),
        (
            "dorm3d_resource.json",
            r#"{"202202":{"ship_group":20220,"unlock":[5,4,20220]}}"#,
        ),
        (
            "shop_template.json",
            r#"{"270110":{"resource_type":14,"resource_num":800,"discount":100}}"#,
        ),
    ] {
        fs::write(data_path.join(name), data).unwrap();
    }
    let ship = ApartmentShip {
        ship_group: 20220,
        favor_lv: 1,
        ..Default::default()
    };
    let ins = ApartmentIns {
        ship_group: 20220,
        comm_list: vec![CommInfo {
            id: 11,
            ..Default::default()
        }],
        ..Default::default()
    };
    crate::support::state::write(&state_path, serde_json::json!({
        "region":"JP", "account_id":190001, "commander_id":profile.commander_id,
        "exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},
        "guild_membership":"not_joined", "dorm3d":{"ships":{"20220":ship.encode_to_vec()},"ins":{"20220":ins.encode_to_vec()},"rooms":{}}
    }).to_string()).unwrap();
    {
        let (_server, _unauth, mut auth) =
            common::launch(&filtered_snapshot_path, &state_path, Some(&data_path));
        common::login(&mut auth);
        for (packet, payload, expected) in [
            (
                28013,
                Cs28013 {
                    ship_group: 20220,
                    skin: 202202,
                }
                .encode_to_vec(),
                1,
            ),
            (
                28019,
                Cs28019 {
                    room_id: 4,
                    ship_group: 20220,
                }
                .encode_to_vec(),
                0,
            ),
            (
                28013,
                Cs28013 {
                    ship_group: 20220,
                    skin: 202202,
                }
                .encode_to_vec(),
                0,
            ),
            (
                28013,
                Cs28013 {
                    ship_group: 20220,
                    skin: 123,
                }
                .encode_to_vec(),
                1,
            ),
            (
                28032,
                Cs28032 {
                    ship_id: 20220,
                    value: 1,
                }
                .encode_to_vec(),
                0,
            ),
            (
                28032,
                Cs28032 {
                    ship_id: 20220,
                    value: 2,
                }
                .encode_to_vec(),
                1,
            ),
            (
                28034,
                Cs28034 {
                    ship_id: 20220,
                    comm_id: 11,
                }
                .encode_to_vec(),
                0,
            ),
            (
                28034,
                Cs28034 {
                    ship_id: 20220,
                    comm_id: 12,
                }
                .encode_to_vec(),
                1,
            ),
            (28036, Cs28036 { ship_id: 20220 }.encode_to_vec(), 0),
        ] {
            common::send(&mut auth, packet, 5, &payload);
            let frame = read_frame(&mut auth).unwrap().unwrap();
            assert_eq!(frame.packet_id, packet + 1);
            let result = match packet {
                28013 => Sc28014::decode(frame.payload.as_slice()).unwrap().result,
                28032 => Sc28033::decode(frame.payload.as_slice()).unwrap().result,
                28034 => Sc28035::decode(frame.payload.as_slice()).unwrap().result,
                28019 => Sc28020::decode(frame.payload.as_slice()).unwrap().result,
                _ => Sc28037::decode(frame.payload.as_slice()).unwrap().result,
            };
            assert_eq!(result, expected);
        }
    }
    {
        let (_server, _unauth, mut auth) =
            common::launch(&filtered_snapshot_path, &state_path, Some(&data_path));
        common::login(&mut auth);
        common::send(&mut auth, 11001, 6, &[8, 1]);
        loop {
            let frame = read_frame(&mut auth).unwrap().unwrap();
            if frame.packet_id == 28000 {
                let snapshot = Sc28000::decode(frame.payload.as_slice()).unwrap();
                let ship = snapshot
                    .ships
                    .iter()
                    .find(|v| v.ship_group == 20220)
                    .unwrap();
                let ins = snapshot.ins.iter().find(|v| v.ship_group == 20220).unwrap();
                assert_eq!(ship.cur_skin, 202202);
                assert!(ship.visit_time > 0);
                assert_eq!((ins.care_flag, ins.cur_comm_id), (1, 11));
                let room = snapshot.rooms.iter().find(|room| room.id == 4).unwrap();
                assert_eq!(room.ships, vec![20220]);
                break;
            }
            assert_ne!(frame.packet_id, 11002);
        }
    }
    fs::remove_dir_all(root).unwrap();
}
