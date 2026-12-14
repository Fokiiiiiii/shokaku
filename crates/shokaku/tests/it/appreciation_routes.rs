use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};

#[test]
fn music_likes_require_unlock_for_addition() {
    let Some(path) = common::rewrite_fixture(30, 2, true) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state, _, _) = common::start(&path, &snapshot);
    drop(server);
    let data = common::gamedata_dir();
    std::fs::write(data.join("music_collect_config.json"), r#"{"60001":{"unlock_level":[1,1],"unlock_cost":[[2,15009,1]]},"60002":{"unlock_level":[1,0],"unlock_cost":[]}}"#).unwrap();
    let (server, _, mut client) = common::launch(&path, &state, Some(&data));
    common::login(&mut client);
    for (id, action, expected) in [(60001, 0, 1), (60001, 1, 0), (60002, 0, 0)] {
        common::send(
            &mut client,
            17507,
            9,
            &Cs17507 { id, action }.encode_to_vec(),
        );
        let frame = read_frame(&mut client).unwrap().unwrap();
        assert_eq!(
            Sc17508::decode(frame.payload.as_slice()).unwrap().result,
            expected
        );
    }
    common::send(
        &mut client,
        17503,
        9,
        &Cs17503 { id: 60001 }.encode_to_vec(),
    );
    assert_eq!(
        Sc17504::decode(read_frame(&mut client).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(
        &mut client,
        17507,
        9,
        &Cs17507 {
            id: 60001,
            action: 0,
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc17508::decode(read_frame(&mut client).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    drop(server);
    std::fs::remove_file(state).unwrap();
    std::fs::remove_dir_all(data).unwrap();
    std::fs::remove_file(path).unwrap();
}

#[test]
fn appreciation_unlocks_likes_and_persists() {
    let Some(path) = common::rewrite_fixture(30, 2, true) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state, _, _) = common::start(&path, &snapshot);
    drop(server);
    let data = common::gamedata_dir();
    for name in ["gallery_config", "music_collect_config"] {
        std::fs::write(data.join(format!("{name}.json")), r#"{"60001":{"unlock_level":[1,1],"unlock_cost":[[2,15009,1]]},"60002":{"unlock_level":[100,1],"unlock_cost":[]}}"#).unwrap();
    }
    let (server, _, mut client) = common::launch(&path, &state, Some(&data));
    common::login(&mut client);
    for (id, request, expected) in [
        (17501, Cs17501 { id: 60002 }.encode_to_vec(), 1),
        (17501, Cs17501 { id: 60001 }.encode_to_vec(), 0),
        (17501, Cs17501 { id: 60001 }.encode_to_vec(), 1),
        (17503, Cs17503 { id: 60001 }.encode_to_vec(), 0),
        (
            17505,
            Cs17505 {
                id: 60001,
                action: 0,
            }
            .encode_to_vec(),
            0,
        ),
        (
            17507,
            Cs17507 {
                id: 60001,
                action: 0,
            }
            .encode_to_vec(),
            0,
        ),
        (
            17507,
            Cs17507 {
                id: 60001,
                action: 2,
            }
            .encode_to_vec(),
            1,
        ),
    ] {
        common::send(&mut client, id, 9, &request);
        let frame = read_frame(&mut client).unwrap().unwrap();
        assert_eq!(frame.packet_id, id + 1);
        let result = shokaku::wire::WireMessage::parse(&frame.payload)
            .unwrap()
            .varint(1)
            .unwrap();
        assert_eq!(result, expected);
    }
    drop(server);
    let doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state).unwrap()).unwrap();
    assert_eq!(doc["inventory"]["deltas"][0]["amount"], -2);
    for field in ["gallery", "music", "gallery_likes", "music_likes"] {
        assert_eq!(doc["appreciation"][field]["60001"], true);
    }
    let (server, _, mut client) = common::launch(&path, &state, Some(&data));
    common::login(&mut client);
    common::send(
        &mut client,
        17505,
        9,
        &Cs17505 {
            id: 60001,
            action: 1,
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc17506::decode(read_frame(&mut client).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    drop(server);
    std::fs::remove_file(state).unwrap();
    std::fs::remove_dir_all(data).unwrap();
    std::fs::remove_file(path).unwrap();
}

#[test]
fn music_settings_validate_and_persist() {
    let Some(path) = common::rewrite_fixture(30, 2, true) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state, _, _) = common::start(&path, &snapshot);
    drop(server);
    let data = common::gamedata_dir();
    std::fs::write(
        data.join("music_collect_config.json"),
        r#"{"1":{"album_id":1}}"#,
    )
    .unwrap();
    let (server, _, mut client) = common::launch(&path, &state, Some(&data));
    common::login(&mut client);
    for (music_no, music_mode, expected) in [(1, 2, 0), (42, 0, 1), (0, 3, 1), (999, 1, 0)] {
        common::send(
            &mut client,
            17513,
            9,
            &Cs17513 {
                music_no,
                music_mode,
            }
            .encode_to_vec(),
        );
        let frame = read_frame(&mut client).unwrap().unwrap();
        assert_eq!(
            Sc17514::decode(frame.payload.as_slice()).unwrap().result,
            expected
        );
    }
    drop(server);
    let doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state).unwrap()).unwrap();
    assert_eq!(
        doc["appreciation"]["player_settings"],
        serde_json::json!([999, 1])
    );
    std::fs::remove_file(state).unwrap();
    std::fs::remove_dir_all(data).unwrap();
    std::fs::remove_file(path).unwrap();
}
