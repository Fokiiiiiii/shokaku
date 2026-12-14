use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Commanderboxinfo, Commanderinfo, Cs25016, Cs25034, Sc25001, Sc25017, Sc25035},
    protocol::{encode_frame, read_frame},
};

#[test]
fn snapshot_cats_and_boxes_are_shared_by_refresh_and_lock() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let bytes = std::fs::read(path).unwrap();
    let mut input = bytes.as_slice();
    let mut output = Vec::new();
    while let Some(mut frame) = read_frame(&mut input).unwrap() {
        if frame.packet_id == 25001 {
            let mut cats = Sc25001::decode(frame.payload.as_slice()).unwrap();
            cats.commanders = vec![Commanderinfo {
                id: 7,
                template_id: 22021,
                level: 1,
                ..Default::default()
            }];
            cats.r#box = vec![Commanderboxinfo {
                id: 1,
                pool_id: 1,
                begin_time: 10,
                finish_time: 20,
            }];
            frame.payload = cats.encode_to_vec();
        }
        output.extend(encode_frame(frame.packet_id, frame.packet_index, &frame.payload).unwrap());
    }
    let path = crate::support::temp_dir()
        .join(format!("shokaku-cat-initial-{}.frames", std::process::id()));
    std::fs::write(&path, output).unwrap();
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, _, mut client) = common::start(&path, &snapshot);
    common::login(&mut client);
    common::send(
        &mut client,
        25034,
        1,
        &Cs25034 { r#type: 0 }.encode_to_vec(),
    );
    let response = read_frame(&mut client).unwrap().unwrap();
    let boxes = Sc25035::decode(response.payload.as_slice()).unwrap();
    assert_eq!(boxes.box_list[0].finish_time, 20);
    common::send(
        &mut client,
        25016,
        2,
        &Cs25016 {
            commanderid: 7,
            flag: 1,
        }
        .encode_to_vec(),
    );
    let response = read_frame(&mut client).unwrap().unwrap();
    assert_eq!(response.packet_id, 25017);
    assert_eq!(
        Sc25017::decode(response.payload.as_slice()).unwrap().result,
        0
    );
    common::send(
        &mut client,
        25034,
        3,
        &Cs25034 { r#type: 0 }.encode_to_vec(),
    );
    let response = read_frame(&mut client).unwrap().unwrap();
    assert_eq!(response.packet_id, 25035);
    assert_eq!(
        Sc25035::decode(response.payload.as_slice())
            .unwrap()
            .box_list[0]
            .finish_time,
        20
    );
    let state: shokaku::player::document::PlayerDocument =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(state.meowfficer.unwrap().commanders[&7].is_locked, 1);
    drop(server);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_file(path).unwrap();
}
