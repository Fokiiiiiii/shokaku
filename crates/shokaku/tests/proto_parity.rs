use prost::Message;
use shokaku::{
    proto::{Cs12022, Cs12034, Cs12040, Sc12023, Sc12035, Sc12041},
    protocol::Frame,
    ship::lock as ship_lock,
    ship::preference as ship_preference,
    ship::rename as ship_rename,
};
use std::collections::{BTreeMap, BTreeSet};

fn frame(packet_id: u16, payload: Vec<u8>) -> Frame {
    Frame {
        marker: 0,
        packet_id,
        packet_index: 77,
        payload,
    }
}

#[test]
fn generated_ship_packet_types_match_existing_handlers() {
    let owned = BTreeSet::from([7]);
    let lock = Cs12022 {
        ship_id_list: vec![7],
        is_locked: 1,
    };
    let request = frame(12022, lock.encode_to_vec());
    let lock_response =
        ship_lock::handle(&request, &owned, |ids, locked| ids == [7] && locked).unwrap();
    assert_eq!(lock_response.payload, Sc12023 { result: 0 }.encode_to_vec());

    let rename = Cs12034 {
        ship_id: 7,
        name: "翔鶴".to_owned(),
    };
    let request = frame(12034, rename.encode_to_vec());
    let rename_response = ship_rename::handle(
        &request,
        &owned,
        &BTreeMap::from([(
            7,
            ship_rename::ShipRenameInfo {
                proposed: true,
                rename_time: 0,
            },
        )]),
        &BTreeMap::new(),
        ship_rename::RENAME_COOLDOWN,
        |id, name, _| id == 7 && name == "翔鶴",
    )
    .unwrap();
    assert_eq!(
        rename_response.payload,
        Sc12035 { result: 0 }.encode_to_vec()
    );

    let preference = Cs12040 {
        ship_id: 7,
        flag: 1,
    };
    let request = frame(12040, preference.encode_to_vec());
    let preference_response =
        ship_preference::handle(&request, &owned, |id, flag| id == 7 && flag == 1).unwrap();
    assert_eq!(
        preference_response.payload,
        Sc12041 { result: 0 }.encode_to_vec()
    );
}
