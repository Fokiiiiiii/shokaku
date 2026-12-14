use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{
        Cs28001, Cs28003, Cs28005, Cs28007, Cs28009, Sc28000, Sc28002, Sc28004, Sc28006, Sc28008,
        Sc28010,
    },
    protocol::read_frame,
};
use std::{fs, path::PathBuf};

#[test]
fn tcp_dorm3d_room_unlock_persists_through_restart_and_login_sync() {
    let Some(snapshot_path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let snapshot_path = PathBuf::from(snapshot_path);
    let snapshot = Snapshot::load(&snapshot_path, Region::Jp, 190001).unwrap();
    let Some(base) = snapshot
        .frame(28000)
        .and_then(|f| Sc28000::decode(f.payload.as_slice()).ok())
    else {
        eprintln!("skipped: Dorm3d snapshot is absent");
        return;
    };
    assert!(!base.rooms.iter().any(|room| room.id == 1));
    let temp = crate::support::temp_dir().join(format!("shokaku-dorm3d-{}", std::process::id()));
    let state_path = temp.with_extension("json");
    let data_path = temp.with_extension("data");
    fs::create_dir_all(&data_path).unwrap();
    for (name, value) in [
        ("gameset.json", "{}"),
        ("ship_data_statistics.json", "{}"),
        ("ship_skin_template.json", "{}"),
        ("item_data_statistics.json", "{}"),
        (
            "dorm3d_favor_trigger.json",
            r#"{"1":{"id":1,"num":1,"is_repeat":1,"is_daily_max":0}}"#,
        ),
        (
            "dorm3d_rooms.json",
            r#"{"1":{"id":1,"unlock_item":[],"character":[]}}"#,
        ),
    ] {
        fs::write(data_path.join(name), value).unwrap();
    }
    let profile = snapshot.authenticated_profile(190001).unwrap();
    crate::support::state::write(&state_path, serde_json::json!({
        "region":"JP", "account_id":190001, "commander_id":profile.commander_id,
        "exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},
        "guild_membership":"not_joined"
    }).to_string()).unwrap();
    {
        let (_server, _unauth, mut auth) =
            common::launch(&snapshot_path, &state_path, Some(&data_path));
        common::login(&mut auth);
        common::send(&mut auth, 11001, 3, &[8, 1]);
        for _ in 0..64 {
            let frame = read_frame(&mut auth).unwrap().unwrap();
            if frame.packet_id == 11002 {
                break;
            }
        }
        common::send(&mut auth, 28001, 9, &Cs28001 { room_id: 1 }.encode_to_vec());
        let response = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!((response.packet_id, response.packet_index), (28002, 9));
        let response = Sc28002::decode(response.payload.as_slice()).unwrap();
        assert_eq!(response.result, 0);
        assert_eq!(response.room.id, 1);
        for (packet, payload) in [
            (
                28003,
                Cs28003 {
                    ship_group: 999,
                    trigger_id: 1,
                }
                .encode_to_vec(),
            ),
            (28005, Cs28005 { ship_group: 999 }.encode_to_vec()),
            (
                28007,
                Cs28007 {
                    room_id: 999,
                    furnitures: vec![],
                }
                .encode_to_vec(),
            ),
            (
                28009,
                Cs28009 {
                    ship_group: 999,
                    gifts: vec![],
                }
                .encode_to_vec(),
            ),
        ] {
            common::send(&mut auth, packet, 10, &payload);
            let frame = read_frame(&mut auth).unwrap().unwrap();
            assert_eq!(frame.packet_id, packet + 1);
            let result = match packet {
                28003 => Sc28004::decode(frame.payload.as_slice()).unwrap().result,
                28005 => Sc28006::decode(frame.payload.as_slice()).unwrap().result,
                28007 => Sc28008::decode(frame.payload.as_slice()).unwrap().result,
                28009 => Sc28010::decode(frame.payload.as_slice()).unwrap().result,
                _ => unreachable!(),
            };
            assert_eq!(result, 1);
        }
    }
    {
        let (_server, _unauth, mut auth) =
            common::launch(&snapshot_path, &state_path, Some(&data_path));
        common::login(&mut auth);
        common::send(&mut auth, 11001, 4, &[8, 1]);
        let mut restored = None;
        for _ in 0..64 {
            let frame = read_frame(&mut auth).unwrap().unwrap();
            if frame.packet_id == 28000 {
                restored = Some(Sc28000::decode(frame.payload.as_slice()).unwrap());
            }
            if frame.packet_id == 11002 {
                break;
            }
        }
        assert!(restored.unwrap().rooms.iter().any(|room| room.id == 1));
    }
    let _ = fs::remove_file(&state_path);
    let _ = fs::remove_file(state_path.with_extension("redb.lock"));
    let _ = fs::remove_dir_all(data_path);
}

#[test]
fn tcp_dorm3d_room_unlock_retries_return_the_unlocked_room() {
    let Some(snapshot_path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let snapshot_path = PathBuf::from(snapshot_path);
    let snapshot = Snapshot::load(&snapshot_path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let temp =
        crate::support::temp_dir().join(format!("shokaku-dorm3d-retry-{}", std::process::id()));
    fs::create_dir_all(&temp).unwrap();
    let state_path = temp.join("state.json");
    crate::support::state::write(
        &state_path,
        serde_json::json!({
            "region":"JP", "account_id":190001, "commander_id":profile.commander_id,
            "exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},
            "guild_membership":"not_joined"
        })
        .to_string(),
    )
    .unwrap();
    for name in [
        "gameset.json",
        "ship_data_statistics.json",
        "ship_skin_template.json",
        "item_data_statistics.json",
    ] {
        fs::write(temp.join(name), "{}").unwrap();
    }
    fs::write(
        temp.join("dorm3d_rooms.json"),
        r#"{"1":{"id":1,"type":2,"unlock_item":{},"character":{"1":20220}}}"#,
    )
    .unwrap();
    {
        let (_server, _unauth, mut auth) = common::launch(&snapshot_path, &state_path, Some(&temp));
        common::login(&mut auth);
        common::send(&mut auth, 11001, 3, &[8, 1]);
        loop {
            if read_frame(&mut auth).unwrap().unwrap().packet_id == 11002 {
                break;
            }
        }
        let request = Cs28001 { room_id: 1 }.encode_to_vec();
        let unlock = |auth: &mut std::net::TcpStream, index| {
            common::send(auth, 28001, index, &request);
            let frame = read_frame(auth).unwrap().unwrap();
            assert_eq!((frame.packet_id, frame.packet_index), (28002, index));
            Sc28002::decode(frame.payload.as_slice()).unwrap()
        };
        let first = unlock(&mut auth, 9);
        assert_eq!((first.result, first.room.id), (0, 1));
        assert!(first.ins.iter().any(|record| record.ship_group == 20220));
        let saved = crate::support::state::read(&state_path).unwrap();
        assert_eq!(unlock(&mut auth, 10), first);
        assert_eq!(crate::support::state::read(&state_path).unwrap(), saved);
    }
    fs::remove_dir_all(temp).unwrap();
}
