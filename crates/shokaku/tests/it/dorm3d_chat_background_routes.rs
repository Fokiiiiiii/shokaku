use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{ApartmentIns, Cs28030, Sc28000, Sc28031},
    protocol::read_frame,
};
use std::{fs, path::PathBuf};

#[test]
fn dorm3d_background_validates_and_survives_restart() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (data, grant) = common::grant_fixture(&[20220]);
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let root =
        crate::support::temp_dir().join(format!("shokaku-chat-background-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let state_path = root.join("state.json");
    let ins = ApartmentIns {
        ship_group: 20220,
        cur_back: 123,
        ..Default::default()
    };
    crate::support::state::write(&state_path, serde_json::json!({
        "region":"JP", "account_id":190001, "commander_id":profile.commander_id,
        "exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},
        "guild_membership":"not_joined", "dorm3d":{"ins":{"20220":ins.encode_to_vec()}}
    }).to_string()).unwrap();
    {
        let (_server, _unauth, mut auth) =
            common::launch_with_grant(&path, &state_path, Some(&data), Some(&grant));
        common::login(&mut auth);
        for (ship_id, back_id, expected) in [
            (20220, u32::MAX, 1),
            (u32::MAX, 0, 1),
            (20220, 12203, 1),
            (20220, 12201, 0),
        ] {
            common::send(
                &mut auth,
                28030,
                5,
                &Cs28030 { ship_id, back_id }.encode_to_vec(),
            );
            let frame = read_frame(&mut auth).unwrap().unwrap();
            assert_eq!(frame.packet_id, 28031);
            assert_eq!(
                Sc28031::decode(frame.payload.as_slice()).unwrap().result,
                expected
            );
        }
    }
    {
        let (_server, _unauth, mut auth) =
            common::launch_with_grant(&path, &state_path, Some(&data), Some(&grant));
        common::login(&mut auth);
        common::send(&mut auth, 11001, 6, &[8, 1]);
        loop {
            let frame = read_frame(&mut auth).unwrap().unwrap();
            if frame.packet_id == 28000 {
                let snapshot = Sc28000::decode(frame.payload.as_slice()).unwrap();
                assert_eq!(
                    snapshot
                        .ins
                        .iter()
                        .find(|v| v.ship_group == 20220)
                        .unwrap()
                        .cur_back,
                    12201
                );
                break;
            }
            assert_ne!(frame.packet_id, 11002);
        }
    }
    fs::remove_dir_all(root).unwrap();
    fs::remove_dir_all(data).unwrap();
}
