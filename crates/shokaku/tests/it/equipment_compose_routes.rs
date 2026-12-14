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
fn equipment_compose_spends_material_and_persists() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let mut input = fs::read(path).unwrap().as_slice().to_vec();
    let mut source = input.as_slice();
    let mut output = Vec::new();
    while let Some(mut frame) = read_frame(&mut source).unwrap() {
        match frame.packet_id {
            11003 => {
                let mut msg = Sc11003::decode(frame.payload.as_slice()).unwrap();
                msg.equip_bag_max = 2;
                msg.resource_list.retain(|v| v.r#type != 1);
                msg.resource_list.push(Resource {
                    r#type: 1,
                    num: 1000,
                });
                frame.payload = msg.encode_to_vec();
            }
            15001 => {
                let mut msg = Sc15001::decode(frame.payload.as_slice()).unwrap();
                msg.item_list.retain(|v| v.id != 17003);
                msg.item_list.push(Iteminfo {
                    id: 17003,
                    count: 10,
                });
                frame.payload = msg.encode_to_vec();
            }
            14001 => {
                let mut msg = Sc14001::decode(frame.payload.as_slice()).unwrap();
                msg.equip_list.clear();
                frame.payload = msg.encode_to_vec();
            }
            _ => {}
        }
        output.extend(encode_frame(frame.packet_id, frame.packet_index, &frame.payload).unwrap());
    }
    input.clear();
    let fixture =
        crate::support::temp_dir().join(format!("shokaku-compose-fixture-{}", std::process::id()));
    fs::write(&fixture, output).unwrap();
    let snapshot = Snapshot::load(&fixture, Region::Jp, 190001).unwrap();
    let (server, state, _, _) = common::start(&fixture, &snapshot);
    drop(server);
    let dir = common::gamedata_dir();
    fs::write(dir.join("equip_data_template.json"), r#"{"500":{}}"#).unwrap();
    fs::write(
        dir.join("compose_data_template.json"),
        r#"{"10":{"equip_id":500,"material_id":17003,"material_num":3,"gold_num":20}}"#,
    )
    .unwrap();
    let mut doc: shokaku::player::document::PlayerDocument =
        serde_json::from_slice(&crate::support::state::read(&state).unwrap()).unwrap();
    doc.equipment.as_mut().unwrap().counts.insert(501, 1);
    doc.normal_shop = Some(shokaku::shop::normal::NormalShopState {
        capacities: [(11, 1)].into(),
        ..Default::default()
    });
    crate::support::state::write(&state, serde_json::to_vec(&doc).unwrap()).unwrap();
    let (_server, mut unauth, mut auth) = common::launch(&fixture, &state, Some(&dir));
    let req = Cs14006 { id: 10, num: 2 }.encode_to_vec();
    common::rejection_or_silence(&mut unauth, 14006, &req);
    common::login(&mut auth);
    common::send(&mut auth, 14006, 1, &req);
    assert_eq!(
        Sc14007::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(
        &mut auth,
        14006,
        2,
        &Cs14006 { id: 10, num: 1 }.encode_to_vec(),
    );
    assert_ne!(
        Sc14007::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    let doc: shokaku::player::document::PlayerDocument =
        serde_json::from_slice(&crate::support::state::read(&state).unwrap()).unwrap();
    assert_eq!(doc.equipment.as_ref().unwrap().counts[&500], 2);
    let inv = Inventory::import_packets(
        snapshot.payload(11003).unwrap(),
        snapshot.payload(15001).unwrap(),
    )
    .unwrap()
    .effective(doc.inventory.as_ref().unwrap());
    assert_eq!(inv.balance(DropKind::Resource, 1), 960);
    assert_eq!(inv.balance(DropKind::Item, 17003), 4);
    let _ = fs::remove_file(fixture);
    let _ = fs::remove_file(state);
    let _ = fs::remove_dir_all(dir);
}
