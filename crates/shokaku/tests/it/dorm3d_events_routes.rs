use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{ApaEventInfo, ApartmentShip, Cs28023, Sc28000, Sc28024, Sc28025},
    protocol::read_frame,
};
use std::{fs, path::PathBuf};

#[test]
fn dorm3d_events_unlock_once_and_survive_reconnect() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let root = crate::support::temp_dir().join(format!("shokaku-events-{}", std::process::id()));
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
            "dorm3d_ins_unlock.json",
            r#"{"1":{"type":1,"content":20220101,"trigger_type":156,"trigger_num":2}}"#,
        ),
        (
            "dorm3d_ins_chat_group.json",
            r#"{"20220101":{"ship_group":20220}}"#,
        ),
    ] {
        fs::write(data_path.join(name), data).unwrap();
    }
    let ship = ApartmentShip {
        ship_group: 20220,
        ..Default::default()
    };
    crate::support::state::write(&state_path, serde_json::json!({"region":"JP", "account_id":190001, "commander_id":profile.commander_id, "exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]}, "guild_membership":"not_joined", "dorm3d":{"ships":{"20220":ship.encode_to_vec()}}}).to_string()).unwrap();
    {
        let (_server, _unauth, mut auth) = common::launch(&path, &state_path, Some(&data_path));
        common::login(&mut auth);
        for (kind, value, result, push) in [
            (156, 1, 0, false),
            (157, 1, 1, false),
            (156, 1, 0, true),
            (156, 1, 0, false),
        ] {
            let req = Cs28023 {
                event_list: vec![ApaEventInfo {
                    ship_id: 20220,
                    event_type: kind,
                    value,
                }],
            };
            common::send(&mut auth, 28023, 5, &req.encode_to_vec());
            let frame = read_frame(&mut auth).unwrap().unwrap();
            assert_eq!(frame.packet_id, 28024);
            assert_eq!(
                Sc28024::decode(frame.payload.as_slice()).unwrap().result,
                result
            );
            if push {
                let frame = read_frame(&mut auth).unwrap().unwrap();
                assert_eq!(frame.packet_id, 28025);
                let list = Sc28025::decode(frame.payload.as_slice()).unwrap().list;
                assert_eq!(
                    (list.len(), list[0].act_id, list[0].ship_id),
                    (1, 20220101, 20220)
                );
            }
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
                let ins = snapshot.ins.iter().find(|v| v.ship_group == 20220).unwrap();
                assert_eq!(ins.comm_list.len(), 1);
                assert_eq!(ins.comm_list[0].id, 20220101);
                break;
            }
            assert_ne!(frame.packet_id, 11002);
        }
    }
    fs::remove_dir_all(root).unwrap();
}
