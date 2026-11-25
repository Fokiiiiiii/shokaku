#[allow(dead_code)]
mod common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::{encode_frame, read_frame},
};
use std::fs;

#[test]
fn ship_equipment_upgrade_spends_and_survives_login() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let data = fs::read(path).unwrap();
    let mut input = data.as_slice();
    let mut output = Vec::new();
    let mut ship_id = 0;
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
            12001 => {
                use shokaku::wire::{WireMessage, WireValue};
                let mut msg = WireMessage::parse(&frame.payload).unwrap();
                let field = msg.fields.iter_mut().find(|field| field.tag == 1).unwrap();
                let WireValue::LengthDelimited(bytes) = &mut field.value else {
                    panic!()
                };
                let mut ship = WireMessage::parse(bytes).unwrap();
                ship_id = ship.last_varint(1).unwrap() as u32;
                ship.fields.retain(|field| field.tag != 5);
                let mut equipment = WireMessage::default();
                equipment.set_varint(1, 500);
                equipment.set_varint(2, 17);
                ship.fields.push(shokaku::wire::WireField {
                    tag: 5,
                    value: WireValue::LengthDelimited(equipment.encode()),
                });
                *bytes = ship.encode();
                frame.payload = msg.encode();
            }
            _ => {}
        }
        output.extend(encode_frame(frame.packet_id, frame.packet_index, &frame.payload).unwrap());
    }
    let fixture =
        std::env::temp_dir().join(format!("shokaku-ship-equip-fixture-{}", std::process::id()));
    fs::write(&fixture, output).unwrap();
    let snapshot = Snapshot::load(&fixture, Region::Jp, 190001).unwrap();
    let (server, state, _, _) = common::start(&fixture, &snapshot);
    drop(server);
    let dir = common::gamedata_dir();
    fs::write(dir.join("equip_data_template.json"), r#"{"500":{"next":501,"trans_use_gold":30,"trans_use_item":{"1":{"1":17001,"2":2}}},"501":{"next":502,"trans_use_gold":90,"trans_use_item":{"1":{"1":17001,"2":5}}},"502":{"next":0}}"#).unwrap();
    let (_server, mut unauth, mut auth) = common::launch(&fixture, &state, Some(&dir));
    let req = Cs14002 {
        ship_id,
        pos: 1,
        lv: 2,
    }
    .encode_to_vec();
    common::rejection_or_silence(&mut unauth, 14002, &req);
    common::login(&mut auth);
    common::rejection_or_silence(&mut auth, 14002, &[]);
    common::send(&mut auth, 14002, 7, &req);
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(
        (
            response.packet_id,
            Sc14003::decode(response.payload.as_slice()).unwrap().result
        ),
        (14003, 0)
    );
    common::send(&mut auth, 14002, 8, &req);
    assert_ne!(
        Sc14003::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    let document: shokaku::player::document::PlayerDocument =
        serde_json::from_slice(&fs::read(&state).unwrap()).unwrap();
    assert_eq!(document.ship_equipment_upgrades[&ship_id][&1], 502);
    let inventory = shokaku::inventory::Inventory::from_login(
        snapshot.payload(11003).unwrap(),
        snapshot.payload(15001).unwrap(),
    )
    .unwrap()
    .effective(document.inventory.as_ref().unwrap());
    assert_eq!(
        inventory.balance(shokaku::inventory::DropKind::Resource, 1),
        880
    );
    assert_eq!(
        inventory.balance(shokaku::inventory::DropKind::Item, 17001),
        3
    );
    let frame = shokaku::protocol::Frame {
        packet_id: 11001,
        packet_index: 1,
        marker: 0,
        payload: vec![8, 1],
    };
    let projected =
        shokaku::login::projection::project(&snapshot, 190001, &frame, &document, 1).unwrap();
    let mut bytes = projected.as_slice();
    let mut found = false;
    while let Some(frame) = read_frame(&mut bytes).unwrap() {
        if frame.packet_id == 12001 {
            let message = shokaku::wire::WireMessage::parse(&frame.payload).unwrap();
            let ship = message
                .repeated(1)
                .filter_map(|v| v.as_bytes())
                .filter_map(shokaku::wire::WireMessage::parse)
                .find(|v| v.last_varint(1) == Some(u64::from(ship_id)))
                .unwrap();
            let equipment = shokaku::wire::WireMessage::parse(
                ship.repeated(5).next().unwrap().as_bytes().unwrap(),
            )
            .unwrap();
            assert_eq!(
                (equipment.last_varint(1), equipment.last_varint(2)),
                (Some(502), Some(17))
            );
            found = true;
        }
    }
    assert!(found);
    let _ = fs::remove_file(fixture);
    let _ = fs::remove_file(state);
    let _ = fs::remove_dir_all(dir);
}
