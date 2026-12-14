use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{ApartmentRoom, ApartmentShip, Cs28011, Sc28000, Sc28012},
    protocol::read_frame,
};
use std::{fs, path::PathBuf};

#[test]
fn dorm3d_collection_checks_unlock_and_persists() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let root =
        crate::support::temp_dir().join(format!("shokaku-collection-{}", std::process::id()));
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
            "dorm3d_collection_template.json",
            r#"{"1":{"room_id":1,"unlock":[1,20220,1],"award":0},"2":{"room_id":1,"unlock":[1,20220,2],"award":0}}"#,
        ),
    ] {
        fs::write(data_path.join(name), data).unwrap();
    }
    let room = ApartmentRoom {
        id: 1,
        ..Default::default()
    };
    let ship = ApartmentShip {
        ship_group: 20220,
        favor_lv: 1,
        ..Default::default()
    };
    crate::support::state::write(&state_path, serde_json::json!({"region":"JP", "account_id":190001, "commander_id":profile.commander_id, "exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]}, "guild_membership":"not_joined", "dorm3d":{"ships":{"20220":ship.encode_to_vec()},"rooms":{"1":room.encode_to_vec()}}}).to_string()).unwrap();
    {
        let (_server, _unauth, mut auth) = common::launch(&path, &state_path, Some(&data_path));
        common::login(&mut auth);
        for (room_id, collection_id, expected) in [(1, 2, 1), (2, 1, 1), (1, 1, 0), (1, 1, 1)] {
            common::send(
                &mut auth,
                28011,
                5,
                &Cs28011 {
                    room_id,
                    collection_id,
                    ship_group: 20220,
                }
                .encode_to_vec(),
            );
            let frame = read_frame(&mut auth).unwrap().unwrap();
            assert_eq!(frame.packet_id, 28012);
            assert_eq!(
                Sc28012::decode(frame.payload.as_slice()).unwrap().result,
                expected
            );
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
                assert!(
                    snapshot
                        .rooms
                        .iter()
                        .find(|r| r.id == 1)
                        .unwrap()
                        .collections
                        .contains(&1)
                );
                break;
            }
            assert_ne!(frame.packet_id, 11002);
        }
    }
    fs::remove_dir_all(root).unwrap();
}
