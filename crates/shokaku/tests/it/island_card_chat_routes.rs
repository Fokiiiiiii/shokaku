use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};

#[test]
fn island_card_chat_and_themes_round_trip() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let id = snapshot.authenticated_profile(190001).unwrap().commander_id;
    let (_server, state_path, _unauth, mut auth) = common::start(&path, &snapshot);
    common::login(&mut auth);
    let theme = PbPlacementTheme {
        id: 1,
        name: "test".into(),
        placed_data: Default::default(),
    };
    common::send(&mut auth, 21317, 1, &Cs21317 { theme }.encode_to_vec());
    assert_eq!(
        Sc21318::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(&mut auth, 21321, 2, &Cs21321 { id }.encode_to_vec());
    let themes =
        Sc21322::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(themes.theme_list[0].name, "test");
    common::send(
        &mut auth,
        21328,
        3,
        &Cs21328 {
            r#type: 1,
            picture: "4001".into(),
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc21329::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(
        &mut auth,
        21326,
        4,
        &Cs21326 { user_id: id }.encode_to_vec(),
    );
    let card = Sc21327::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!((card.picture.as_str(), card.lv), ("4001", 1));
    common::send(
        &mut auth,
        21323,
        5,
        &Cs21323 {
            island_id: id,
            content: "hello".into(),
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc21324::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    let push = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(push.packet_id, 21325);
    assert_eq!(
        Sc21325::decode(push.payload.as_slice()).unwrap().content,
        "hello"
    );
    let state: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(state["island_card_picture"], "4001");
}

#[test]
fn island_card_chat_saved_peer_can_be_visited() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let id = snapshot.authenticated_profile(190001).unwrap().commander_id;
    let target = 999992;
    let (server, state_path, _, client) = common::start(&path, &snapshot);
    drop((client, server));
    let profile = FriendInfo {
        id: target,
        name: "Neighbor".into(),
        lv: 33,
        ..Default::default()
    };
    let island = Sc21201 {
        island: PbIsland {
            public_data: PbIslandPublic {
                id: target,
                name: "Neighbor island".into(),
                flag_list: vec![1, 4],
                level: 4,
                storage_level: 1,
                agora_level: 1,
                ..Default::default()
            },
            private_data: Some(PbIslandPrivate {
                invite_code: "invite-1".into(),
                flag_list: vec![
                    PbSetFlag { r#type: 1, flag: 1 },
                    PbSetFlag { r#type: 2, flag: 1 },
                ],
                ..Default::default()
            }),
        },
        player_position: PbPlayerPosRecord {
            map_id: 1004,
            ..Default::default()
        },
    };
    let dorm = Sc19001 {
        name: "Neighbor dorm".into(),
        lv: 3,
        ..Default::default()
    };
    let mut state: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    state["friend_social"] = serde_json::json!({ "friends": [profile.encode_to_vec()] });
    state["local_peers"] = serde_json::json!({ target.to_string(): {
        "profile": profile.encode_to_vec(),
        "island": { "snapshot": island.encode_to_vec() },
        "backyard": { "snapshot": dorm.encode_to_vec() }
    }});
    crate::support::state::write(&state_path, serde_json::to_vec(&state).unwrap()).unwrap();
    let (server, _, mut client) = common::launch(&path, &state_path, None);
    common::login(&mut client);

    common::send(
        &mut client,
        50018,
        1,
        &Cs50018 {
            user_id_list: vec![target],
        }
        .encode_to_vec(),
    );
    assert_eq!(read::<Sc50019>(&mut client).user_list, [profile]);
    common::send(
        &mut client,
        19101,
        2,
        &Cs19101 { user_id: target }.encode_to_vec(),
    );
    assert_eq!(read::<Sc19102>(&mut client).name, "Neighbor dorm");
    common::send(
        &mut client,
        21326,
        3,
        &Cs21326 { user_id: target }.encode_to_vec(),
    );
    let card: Sc21327 = read(&mut client);
    assert_eq!(
        (
            card.name.as_str(),
            card.lv,
            card.social_flag,
            card.label_view_flag
        ),
        ("Neighbor island", 4, 1, 1)
    );
    common::send(
        &mut client,
        21202,
        4,
        &Cs21202 {
            island_id: 0,
            code: Some("invite-1".into()),
        }
        .encode_to_vec(),
    );
    let entered: Sc21203 = read(&mut client);
    assert_eq!((entered.result, entered.island_id), (0, target));
    common::send(
        &mut client,
        21200,
        5,
        &Cs21200 { island_id: target }.encode_to_vec(),
    );
    let shared: Sc21201 = read(&mut client);
    assert_eq!(shared.island.public_data.name, "Neighbor island");
    assert!(shared.island.private_data.is_none());
    for (island_id, result) in [(id, 1), (target, 0)] {
        common::send(
            &mut client,
            21213,
            6,
            &Cs21213 {
                island_id,
                map_id: 1004,
            }
            .encode_to_vec(),
        );
        assert_eq!(read::<Sc21214>(&mut client).result, result);
    }
    common::send(
        &mut client,
        21323,
        7,
        &Cs21323 {
            island_id: target,
            content: "visit".into(),
        }
        .encode_to_vec(),
    );
    assert_eq!(read::<Sc21324>(&mut client).result, 0);
    let push: Sc21325 = read(&mut client);
    assert_eq!(
        (push.island_id, push.user_id, push.content.as_str()),
        (target, id, "visit")
    );
    common::send(
        &mut client,
        21204,
        8,
        &Cs21204 { island_id: target }.encode_to_vec(),
    );
    assert_eq!(read::<Sc21205>(&mut client).result, 0);
    common::send(
        &mut client,
        21213,
        9,
        &Cs21213 {
            island_id: target,
            map_id: 1004,
        }
        .encode_to_vec(),
    );
    assert_eq!(read::<Sc21214>(&mut client).result, 1);

    common::send(
        &mut client,
        50001,
        10,
        &Cs50001 {
            r#type: 0,
            keyword: target.to_string(),
        }
        .encode_to_vec(),
    );
    assert_eq!(read::<Sc50002>(&mut client).player.unwrap().id, target);
    common::send(
        &mut client,
        50011,
        11,
        &Cs50011 { id: target }.encode_to_vec(),
    );
    assert_eq!(read::<Sc50012>(&mut client).result, 0);
    let push = read_frame(&mut client).unwrap().unwrap();
    assert_eq!(push.packet_id, 50013);
    assert_eq!(Sc50013::decode(push.payload.as_slice()).unwrap().id, target);
    common::send(
        &mut client,
        50109,
        12,
        &Cs50109 { id: target }.encode_to_vec(),
    );
    assert_eq!(read::<Sc50110>(&mut client).result, 0);
    common::send(
        &mut client,
        11401,
        13,
        &Cs11401 { room_id: 0 }.encode_to_vec(),
    );
    assert_eq!(read::<Sc11402>(&mut client).result, 0);
    drop((client, server));
    let (server, _, mut client) = common::launch(&path, &state_path, None);
    common::login(&mut client);
    common::send(&mut client, 11001, 1, &[8, 1]);
    let profile = (0..10)
        .find_map(|_| {
            let frame = read_frame(&mut client).unwrap().unwrap();
            (frame.packet_id == 11003).then(|| Sc11003::decode(frame.payload.as_slice()).unwrap())
        })
        .unwrap();
    assert_eq!((profile.id, profile.chat_room_id), (id, 0));
    drop((client, server));
}

fn read<T: Message + Default>(client: &mut std::net::TcpStream) -> T {
    T::decode(read_frame(client).unwrap().unwrap().payload.as_slice()).unwrap()
}
