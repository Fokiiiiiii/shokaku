use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::{encode_frame, read_frame},
};
use std::fs;

#[test]
fn equipment_upgrade_spends_and_persists() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let data = fs::read(path).unwrap();
    let mut input = data.as_slice();
    let mut output = Vec::new();
    while let Some(mut frame) = read_frame(&mut input).unwrap() {
        match frame.packet_id {
            11003 => {
                let mut msg = Sc11003::decode(frame.payload.as_slice()).unwrap();
                msg.resource_list.retain(|v| v.r#type != 1);
                msg.resource_list.push(Resource {
                    r#type: 1,
                    num: 1000,
                });
                frame.payload = msg.encode_to_vec();
            }
            15001 => {
                let mut msg = Sc15001::decode(frame.payload.as_slice()).unwrap();
                msg.item_list.retain(|v| v.id != 17001);
                msg.item_list.push(Iteminfo {
                    id: 17001,
                    count: 10,
                });
                frame.payload = msg.encode_to_vec();
            }
            14001 => {
                let mut msg = Sc14001::decode(frame.payload.as_slice()).unwrap();
                msg.equip_list.retain(|v| !(500..=502).contains(&v.id));
                msg.equip_list.push(Equipinfo { id: 500, count: 1 });
                frame.payload = msg.encode_to_vec();
            }
            _ => {}
        }
        output.extend(encode_frame(frame.packet_id, frame.packet_index, &frame.payload).unwrap());
    }
    let fixture = crate::support::temp_dir()
        .join(format!("shokaku-equipment-fixture-{}", std::process::id()));
    fs::write(&fixture, output).unwrap();
    let snapshot = Snapshot::load(&fixture, Region::Jp, 190001).unwrap();
    let (server, state, _, _) = common::start(&fixture, &snapshot);
    drop(server);
    let dir = common::gamedata_dir();
    fs::write(dir.join("equip_data_template.json"), r#"{"500":{"next":501,"trans_use_gold":30,"trans_use_item":{"1":{"1":17001,"2":2}}},"501":{"next":502,"trans_use_gold":90,"trans_use_item":{"1":{"1":17001,"2":5}}},"502":{"next":0}}"#).unwrap();
    let (_server, mut unauth, mut auth) = common::launch(&fixture, &state, Some(&dir));
    let req = Cs14004 {
        equip_id: 500,
        lv: 2,
    }
    .encode_to_vec();
    common::rejection_or_silence(&mut unauth, 14004, &req);
    common::login(&mut auth);
    common::rejection_or_silence(&mut auth, 14004, &[]);
    common::send(&mut auth, 14004, 7, &req);
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(
        (
            frame.packet_id,
            Sc14005::decode(frame.payload.as_slice()).unwrap().result
        ),
        (14005, 0)
    );
    common::send(&mut auth, 14004, 8, &req);
    assert_ne!(
        Sc14005::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    let document: shokaku::player::document::PlayerDocument =
        serde_json::from_slice(&crate::support::state::read(&state).unwrap()).unwrap();
    let equipment = document.equipment.as_ref().unwrap();
    assert_eq!(equipment.counts.get(&500), Some(&0));
    assert_eq!(equipment.counts.get(&502), Some(&1));
    let projected =
        shokaku::equipment::upgrade::project(snapshot.payload(14001).unwrap(), equipment).unwrap();
    let msg = Sc14001::decode(projected.as_slice()).unwrap();
    assert!(msg.equip_list.iter().any(|v| v.id == 502 && v.count == 1));
    let inventory = shokaku::inventory::ledger::Inventory::import_packets(
        snapshot.payload(11003).unwrap(),
        snapshot.payload(15001).unwrap(),
    )
    .unwrap()
    .effective(document.inventory.as_ref().unwrap());
    assert_eq!(
        inventory.balance(shokaku::inventory::ledger::DropKind::Resource, 1),
        880
    );
    assert_eq!(
        inventory.balance(shokaku::inventory::ledger::DropKind::Item, 17001),
        3
    );
    let _ = fs::remove_file(fixture);
    let _ = fs::remove_file(state);
    let _ = fs::remove_dir_all(dir);
}
