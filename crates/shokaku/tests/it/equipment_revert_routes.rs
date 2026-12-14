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
fn equipment_revert_restores_gear_and_costs_atomically() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let data = fs::read(path).unwrap();
    let mut input = data.as_slice();
    let mut output = Vec::new();
    while let Some(mut frame) = read_frame(&mut input).unwrap() {
        if frame.packet_id == 14001 {
            let mut msg = Sc14001::decode(frame.payload.as_slice()).unwrap();
            msg.equip_list.retain(|v| v.id != 500 && v.id != 502);
            msg.equip_list.push(Equipinfo { id: 502, count: 1 });
            frame.payload = msg.encode_to_vec();
        }
        if frame.packet_id == 15001 {
            let mut msg = Sc15001::decode(frame.payload.as_slice()).unwrap();
            msg.item_list.retain(|v| v.id != 15007);
            msg.item_list.push(Iteminfo {
                id: 15007,
                count: 1,
            });
            frame.payload = msg.encode_to_vec();
        }
        output.extend(encode_frame(frame.packet_id, frame.packet_index, &frame.payload).unwrap());
    }
    let fixture =
        crate::support::temp_dir().join(format!("shokaku-revert-fixture-{}", std::process::id()));
    fs::write(&fixture, output).unwrap();
    let snapshot = Snapshot::load(&fixture, Region::Jp, 190001).unwrap();
    let (server, state, _, _) = common::start(&fixture, &snapshot);
    drop(server);
    let dir = common::gamedata_dir();
    fs::write(
        dir.join("gameset.json"),
        r#"{"max_gold":{"key_value":600000}}"#,
    )
    .unwrap();
    fs::write(dir.join("equip_data_template.json"), r#"{"500":{"prev":0,"trans_use_item":[[17001,2]]},"501":{"prev":500,"trans_use_gold":90,"trans_use_item":[[17001,5]]},"502":{"prev":501,"trans_use_gold":150}}"#).unwrap();
    let (_server, mut unauth, mut auth) = common::launch(&fixture, &state, Some(&dir));
    let request = Cs14010 { equip_id: 502 }.encode_to_vec();
    common::rejection_or_silence(&mut unauth, 14010, &request);
    common::login(&mut auth);
    common::send(&mut auth, 14010, 1, &request);
    assert_eq!(
        Sc14011::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(&mut auth, 14010, 2, &request);
    assert_ne!(
        Sc14011::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    let doc: shokaku::player::document::PlayerDocument =
        serde_json::from_slice(&crate::support::state::read(&state).unwrap()).unwrap();
    let original = Inventory::import_packets(
        snapshot.payload(11003).unwrap(),
        snapshot.payload(15001).unwrap(),
    )
    .unwrap();
    let effective = original.effective(doc.inventory.as_ref().unwrap());
    assert_eq!(effective.balance(DropKind::Item, 15007), 0);
    assert_eq!(
        effective.balance(DropKind::Item, 17001),
        original.balance(DropKind::Item, 17001) + 7
    );
    assert_eq!(
        effective.balance(DropKind::Resource, 1),
        original.balance(DropKind::Resource, 1) + 240
    );
    let projected = shokaku::equipment::upgrade::project(
        snapshot.payload(14001).unwrap(),
        doc.equipment.as_ref().unwrap(),
    )
    .unwrap();
    let equips = Sc14001::decode(projected.as_slice()).unwrap().equip_list;
    assert!(equips.iter().any(|v| v.id == 500 && v.count == 1));
    assert!(!equips.iter().any(|v| v.id == 502));
    let _ = fs::remove_file(fixture);
    let _ = fs::remove_file(state);
    let _ = fs::remove_dir_all(dir);
}
