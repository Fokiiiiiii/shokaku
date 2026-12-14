use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{
        Cs21200, Cs23003, Cs23005, Cs23025, Cs23027, Cs23029, Cs23103, Cs23106, Cs23109, Cs23111,
        PbGameTypeShip, Sc21201, Sc23004, Sc23026, Sc23028, Sc23030, Sc23101, Sc23104, Sc23105,
        Sc23107, Sc23112,
    },
    protocol::read_frame,
};

#[test]
fn playroom_rank_load_view_dress_and_cheater_operations_routes() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let commander = snapshot.authenticated_profile(190001).unwrap().commander_id;
    let (server, state_path, _, mut auth) = common::start(&path, &snapshot);
    common::login(&mut auth);
    common::send(
        &mut auth,
        23005,
        1,
        &Cs23005 {
            r#type: 1,
            game_type: 101,
        }
        .encode_to_vec(),
    );
    let created =
        shokaku::proto::Sc23006::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap();

    assert!(created.room.is_some());
    common::send(
        &mut auth,
        23025,
        2,
        &Cs23025 { game_type: 101 }.encode_to_vec(),
    );
    assert!(
        Sc23026::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .rank_list
            .is_empty()
    );

    common::send(
        &mut auth,
        23027,
        3,
        &Cs23027 { progress: 100 }.encode_to_vec(),
    );
    assert_eq!(
        Sc23028::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );

    common::send(
        &mut auth,
        23029,
        4,
        &Cs23029 {
            r#type: 1,
            game_type: 101,
            ship_id: 0,
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc23030::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );

    common::send(
        &mut auth,
        21200,
        5,
        &Cs21200 {
            island_id: commander,
        }
        .encode_to_vec(),
    );
    let island =
        Sc21201::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(
        island.island.public_data.ship_sys.game_ship_list,
        [PbGameTypeShip {
            game_type: 101,
            ship_id: 0,
        }]
    );

    common::send(&mut auth, 23003, 6, &Cs23003 { arg: 1 }.encode_to_vec());
    let room = Sc23004::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert!(
        room.room.unwrap().player_list[0]
            .user_view
            .iter()
            .any(|view| view.game_type == 101 && view.ship_id == 0)
    );

    common::send(&mut auth, 23109, 6, &Cs23109 { bot_num: 1 }.encode_to_vec());
    assert_eq!(read_frame(&mut auth).unwrap().unwrap().packet_id, 23110);
    let start =
        Sc23101::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(start.player_list.len(), 2);
    common::send(
        &mut auth,
        23103,
        6,
        &Cs23103 {
            r#type: 1,
            arg_list: vec![4, 5],
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc23104::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    for (id, cards) in [(commander, 2), (u32::MAX - 1, 1)] {
        let frame = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!(frame.packet_id, 23105);
        let update = Sc23105::decode(frame.payload.as_slice()).unwrap();
        assert_eq!((update.user_id, update.return_list), (id, vec![0, cards]));
    }
    common::send(&mut auth, 23106, 7, &Cs23106 { r#type: 1 }.encode_to_vec());
    let reconnect =
        Sc23107::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(reconnect.card_list, start.card_list[..3]);
    assert_eq!(
        reconnect.player_list[0].player_info,
        start.player_list[0].player_info
    );
    common::send(
        &mut auth,
        23103,
        7,
        &Cs23103 {
            r#type: 2,
            arg_list: vec![4],
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc23104::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        shokaku::minigame::playroom_extended::RESULT_INVALID
    );
    let document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(
        document["cheater_tavern"]["operations"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    for (op, next_type, args) in [(2, 5, vec![0, 1]), (3, 1, vec![2, 0])] {
        common::send(
            &mut auth,
            23103,
            8,
            &Cs23103 {
                r#type: op,
                arg_list: vec![],
            }
            .encode_to_vec(),
        );
        let response = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!(
            Sc23104::decode(response.payload.as_slice()).unwrap().result,
            0
        );
        let push = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!(push.packet_id, 23105);
        let update = Sc23105::decode(push.payload.as_slice()).unwrap();
        assert_eq!(
            (update.r#type, update.next_type, update.return_list),
            (op, next_type, args)
        );
    }
    let round = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(round.packet_id, 23102);
    let round = shokaku::proto::Sc23102::decode(round.payload.as_slice()).unwrap();
    assert_eq!((round.turn_num, round.card_list.len()), (1, 5));
    common::send(&mut auth, 23111, 9, &Cs23111 { r#type: 1 }.encode_to_vec());
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(frame.packet_id, 23112);
    assert_eq!(Sc23112::decode(frame.payload.as_slice()).unwrap().result, 0);
    let document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert!(document.get("cheater_tavern").is_none());
    drop(auth);
    drop(server);
}
