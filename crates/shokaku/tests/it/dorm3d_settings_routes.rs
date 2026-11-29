use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{
        ApartmentIns, ApartmentShip, CommInfo, Cs28013, Cs28032, Cs28034, Cs28036, Sc28000,
        Sc28014, Sc28033, Sc28035, Sc28037,
    },
    protocol::read_frame,
};
use std::{fs, path::PathBuf};

#[test]
fn dorm3d_settings_persist_and_reject_unavailable_values() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let root =
        crate::support::temp_dir().join(format!("shokaku-dorm-settings-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let state_path = root.join("state.json");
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
    ] {
        fs::write(data_path.join(name), data).unwrap();
    }
    let ship = ApartmentShip {
        ship_group: 20220,
        favor_lv: 1,
        skins: vec![202202],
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
    fs::write(&state_path, serde_json::json!({
        "region":"JP", "account_id":190001, "commander_id":profile.commander_id,
        "exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},
        "guild_membership":"not_joined", "dorm3d":{"ships":{"20220":ship.encode_to_vec()},"ins":{"20220":ins.encode_to_vec()}}
    }).to_string()).unwrap();
    {
        let (_server, _unauth, mut auth) = common::launch(&path, &state_path, Some(&data_path));
        common::login(&mut auth);
        for (packet, payload, expected) in [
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
                _ => Sc28037::decode(frame.payload.as_slice()).unwrap().result,
            };
            assert_eq!(result, expected);
        }
    }
    {
        let (_server, _unauth, mut auth) = common::launch(&path, &state_path, Some(&data_path));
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
                break;
            }
            assert_ne!(frame.packet_id, 11002);
        }
    }
    fs::remove_dir_all(root).unwrap();
}
