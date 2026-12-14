use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs50102, Cs50105, Cs50107, Cs50109, Sc50101, Sc50106, Sc50108, Sc50110},
    protocol::read_frame,
};

#[test]
fn public_chat_pushes_and_social_requests_validate() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (_server, state_path, mut unauth, mut auth) = common::start(&path, &snapshot);
    common::rejection_or_silence(
        &mut unauth,
        50102,
        &Cs50102 {
            r#type: 1,
            content: "hello from chat".into(),
        }
        .encode_to_vec(),
    );
    common::login(&mut auth);
    common::send(
        &mut auth,
        50102,
        81,
        &Cs50102 {
            r#type: 1,
            content: "hello from chat".into(),
        }
        .encode_to_vec(),
    );
    let push = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((push.packet_id, push.packet_index), (50101, 0));
    let pushed = Sc50101::decode(push.payload.as_slice()).unwrap();
    assert_eq!(pushed.r#type, 1);
    assert_eq!(pushed.content, "hello from chat");

    for (packet, payload) in [
        (
            50105,
            Cs50105 {
                id: 0,
                content: "hello".into(),
            }
            .encode_to_vec(),
        ),
        (50107, Cs50107 { id: 0 }.encode_to_vec()),
        (50109, Cs50109 { id: u32::MAX }.encode_to_vec()),
    ] {
        common::send(&mut auth, packet, 82, &payload);
        let response = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!(
            (response.packet_id, response.packet_index),
            (packet + 1, 82)
        );
        let result = match packet {
            50105 => Sc50106::decode(response.payload.as_slice()).unwrap().result,
            50107 => Sc50108::decode(response.payload.as_slice()).unwrap().result,
            50109 => Sc50110::decode(response.payload.as_slice()).unwrap().result,
            _ => unreachable!(),
        };
        assert_eq!(result, 9);
    }

    let document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(
        document["social_messages"]["public"][0]["content"],
        "hello from chat"
    );
    std::fs::remove_file(state_path).unwrap();
}
