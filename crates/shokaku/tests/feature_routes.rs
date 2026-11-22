#[allow(dead_code)]
mod common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};

#[test]
fn tcp_feature_routes() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (_server, state_path, mut unauth, mut auth) = common::start(&path, &snapshot);
    let id = *snapshot.owned_ship_ids().iter().next().unwrap();
    let cases: Vec<(u16, Vec<u8>)> = vec![
        (
            12202,
            Cs12202 {
                ship_id: id,
                skin_id: 0,
                skin_shadow: 0,
            }
            .encode_to_vec(),
        ),
        (12204, Cs12204 { flag: 0 }.encode_to_vec()),
        (12206, Cs12206 { flag: 1 }.encode_to_vec()),
        (
            12208,
            Cs12208 {
                ship_shadow_list: vec![Kvdata2 {
                    key: id,
                    value1: 0,
                    value2: 1,
                }],
            }
            .encode_to_vec(),
        ),
        (17107, Cs17107 { ship_group_id: 1 }.encode_to_vec()),
        (11800, Cs11800 { r#type: 0 }.encode_to_vec()),
        (
            12212,
            Cs12212 {
                ship_id_list: vec![1],
            }
            .encode_to_vec(),
        ),
        (
            11007,
            Cs11007 {
                r#type: 1,
                name: "NewName".into(),
            }
            .encode_to_vec(),
        ),
    ];
    for (packet, payload) in &cases {
        common::no_response(&mut unauth, *packet, payload);
    }
    common::login(&mut auth);
    for packet in [12202, 12204, 12206, 17107, 11800, 11007] {
        common::no_response(&mut auth, packet, &[]);
    }
    common::no_response(&mut auth, 12208, &[10, 2, 8, 1]);
    for (packet, payload) in cases {
        common::send(&mut auth, packet, 42, &payload);
        let frame = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!((frame.packet_id, frame.packet_index), (packet + 1, 42));
        match packet {
            12202 => assert_eq!(Sc12203::decode(frame.payload.as_slice()).unwrap().result, 0),
            12204 => assert_eq!(Sc12205::decode(frame.payload.as_slice()).unwrap().result, 0),
            12206 => assert_eq!(Sc12207::decode(frame.payload.as_slice()).unwrap().result, 0),
            12208 => assert_eq!(Sc12209::decode(frame.payload.as_slice()).unwrap().result, 0),
            17107 => assert_eq!(Sc17108::decode(frame.payload.as_slice()).unwrap().result, 0),
            11800 => assert_eq!(
                Sc11801::decode(frame.payload.as_slice())
                    .unwrap()
                    .ship_count as usize,
                snapshot.owned_ship_ids().len()
            ),
            12212 => {
                Sc12213::decode(frame.payload.as_slice()).unwrap();
            }
            11007 => assert_eq!(Sc11008::decode(frame.payload.as_slice()).unwrap().result, 1),
            _ => unreachable!(),
        }
    }
    for request in [
        Cs12202 {
            ship_id: u32::MAX,
            skin_id: 0,
            skin_shadow: 0,
        },
        Cs12202 {
            ship_id: id,
            skin_id: 1,
            skin_shadow: 0,
        },
    ] {
        common::send(&mut auth, 12202, 43, &request.encode_to_vec());
        let frame = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!(Sc12203::decode(frame.payload.as_slice()).unwrap().result, 1);
    }
    let doc: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
    assert_eq!(doc["ship_skins"][id.to_string()]["skin_id"], 0);
    assert_eq!(doc["ship_likes"][0], 1);
    assert_eq!(doc["random_flagship"]["ships"][0]["ship_id"], id);
    assert!(doc.get("commander").is_none());
    assert!(doc.get("inventory").is_none());
    std::fs::remove_file(state_path).unwrap();
}
