use crate::common;
use common::{rejection_or_silence, send};
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs12022, Cs12034, Cs12040, Sc12023, Sc12035, Sc12041},
    protocol::read_frame,
};
use std::fs;

#[test]
fn ship_packets_require_auth_and_fields_and_persist_preference() {
    let Some(snapshot_path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let snapshot_path = std::path::PathBuf::from(snapshot_path);
    let snapshot = Snapshot::load(&snapshot_path, Region::Jp, 190001).unwrap();
    let ship_id = *snapshot.owned_ship_ids().iter().next().unwrap();
    let proposed_ship_id = snapshot.ship_rename_info().iter().find_map(|(id, info)| {
        (info.proposed && snapshot.owned_ship_ids().contains(id)).then_some(*id)
    });
    let rename_ship_id = proposed_ship_id.unwrap_or(ship_id);
    let rename_result = u32::from(proposed_ship_id.is_none());
    let (_server, state_path, mut unauthenticated, mut authenticated) =
        common::start(&snapshot_path, &snapshot);
    let lock = Cs12022 {
        ship_id_list: vec![ship_id],
        is_locked: 1,
    }
    .encode_to_vec();
    let rename = Cs12034 {
        ship_id: rename_ship_id,
        name: String::new(),
    }
    .encode_to_vec();
    let preference = Cs12040 { ship_id, flag: 1 }.encode_to_vec();
    rejection_or_silence(&mut unauthenticated, 12022, &lock);
    rejection_or_silence(&mut unauthenticated, 12034, &rename);
    rejection_or_silence(&mut unauthenticated, 12040, &preference);
    rejection_or_silence(&mut unauthenticated, 12022, &[8, 1]);
    rejection_or_silence(&mut unauthenticated, 12034, &[8, 1]);
    rejection_or_silence(&mut unauthenticated, 12040, &[8, 1]);

    common::login(&mut authenticated);

    for (id, payload) in [
        (12022, &[8, 1][..]),
        (12034, &[8, 1][..]),
        (12040, &[8, 1][..]),
    ] {
        rejection_or_silence(&mut authenticated, id, payload);
    }

    for (id, payload) in [(12022, lock), (12034, rename), (12040, preference)] {
        send(&mut authenticated, id, id, &payload);
        let response = read_frame(&mut authenticated).unwrap().unwrap();
        assert_eq!(response.packet_index, id);
        assert_eq!(response.packet_id, id + 1);
        let result = match id {
            12022 => Sc12023::decode(response.payload.as_slice()).unwrap().result,
            12034 => Sc12035::decode(response.payload.as_slice()).unwrap().result,
            _ => Sc12041::decode(response.payload.as_slice()).unwrap().result,
        };
        assert_eq!(result, if id == 12034 { rename_result } else { 0 });
    }
    let stored: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    let row: Vec<u8> =
        serde_json::from_value(stored["ship_rows"][ship_id.to_string()]["body"].clone()).unwrap();
    let ship = shokaku::wire::WireMessage::parse(&row).unwrap();
    assert_eq!(ship.last_varint(20), Some(1));
    assert_eq!(ship.last_varint(8), Some(1));
    if proposed_ship_id.is_some() {
        let doc: shokaku::player::document::PlayerDocument =
            serde_json::from_value(stored).unwrap();
        assert_eq!(doc.saved_name(rename_ship_id).unwrap().name, "");
    } else {
        let doc: shokaku::player::document::PlayerDocument =
            serde_json::from_value(stored).unwrap();
        assert!(doc.saved_name(rename_ship_id).is_none());
    }
    fs::remove_file(state_path).unwrap();
}
