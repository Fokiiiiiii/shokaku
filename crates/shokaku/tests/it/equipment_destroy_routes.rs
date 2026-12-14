use crate::common;
use prost::Message;
use shokaku::{
    inventory::ledger::{DropKind, Inventory},
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::{encode_frame, read_frame},
};
use std::fs;

#[test]
fn equipment_destroy_awards_and_rejects_invalid_requests_atomically() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let data = fs::read(path).unwrap();
    let mut input = data.as_slice();
    let mut output = Vec::new();
    while let Some(mut frame) = read_frame(&mut input).unwrap() {
        if frame.packet_id == 14001 {
            let mut msg = Sc14001::decode(frame.payload.as_slice()).unwrap();
            msg.equip_list.retain(|v| v.id != 500);
            msg.equip_list.push(Equipinfo { id: 500, count: 3 });
            frame.payload = msg.encode_to_vec();
        }
        output.extend(encode_frame(frame.packet_id, frame.packet_index, &frame.payload).unwrap());
    }
    let fixture =
        crate::support::temp_dir().join(format!("shokaku-destroy-fixture-{}", std::process::id()));
    fs::write(&fixture, output).unwrap();
    let snapshot = Snapshot::load(&fixture, Region::Jp, 190001).unwrap();
    let (server, state, _, _) = common::start(&fixture, &snapshot);
    drop(server);
    let dir = common::gamedata_dir();
    fs::write(
        dir.join("equip_data_template.json"),
        r#"{"500":{"destory_gold":25,"destory_item":[[17003,2]]}}"#,
    )
    .unwrap();
    let (_server, mut unauth, mut auth) = common::launch(&fixture, &state, Some(&dir));
    let request = Cs14008 {
        equip_list: vec![Equipinfo { id: 500, count: 2 }],
    }
    .encode_to_vec();
    common::rejection_or_silence(&mut unauth, 14008, &request);
    common::login(&mut auth);
    common::send(&mut auth, 14008, 1, &request);
    assert_eq!(
        Sc14009::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(&mut auth, 14008, 2, &request);
    assert_ne!(
        Sc14009::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    let doc: shokaku::player::document::PlayerDocument =
        serde_json::from_slice(&crate::support::state::read(&state).unwrap()).unwrap();
    assert_eq!(doc.equipment.as_ref().unwrap().counts[&500], 1);
    let original = Inventory::import_packets(
        snapshot.payload(11003).unwrap(),
        snapshot.payload(15001).unwrap(),
    )
    .unwrap();
    let effective = original.effective(doc.inventory.as_ref().unwrap());
    assert_eq!(
        effective.balance(DropKind::Resource, 1),
        original.balance(DropKind::Resource, 1) + 50
    );
    assert_eq!(
        effective.balance(DropKind::Item, 17003),
        original.balance(DropKind::Item, 17003) + 4
    );
    let projected = shokaku::equipment::upgrade::project(
        snapshot.payload(14001).unwrap(),
        doc.equipment.as_ref().unwrap(),
    )
    .unwrap();
    assert!(
        Sc14001::decode(projected.as_slice())
            .unwrap()
            .equip_list
            .iter()
            .any(|v| v.id == 500 && v.count == 1)
    );
    let _ = fs::remove_file(fixture);
    let _ = fs::remove_file(state);
    let _ = fs::remove_dir_all(dir);
}
