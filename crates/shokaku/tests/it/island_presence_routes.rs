use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs21204, Cs21208, Cs21209, Cs21211, PbSyncObject, Sc21203, Sc21205, Sc21210},
    protocol::read_frame,
};

fn read<T: Message + Default>(stream: &mut std::net::TcpStream) -> T {
    T::decode(read_frame(stream).unwrap().unwrap().payload.as_slice()).unwrap()
}

#[test]
fn island_presence_queue_control_sync_exit() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let base = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let id = base.authenticated_profile(190001).unwrap().commander_id;
    let (server, state_path, _, mut auth) = common::start(&path, &base);
    common::login(&mut auth);
    common::send(
        &mut auth,
        21208,
        1,
        &Cs21208 { island_id: id }.encode_to_vec(),
    );
    let response: Sc21203 = read(&mut auth);
    assert_eq!((response.result, response.island_id), (0, id));
    common::send(
        &mut auth,
        21209,
        2,
        &Cs21209 {
            island_id: id,
            obj_id: 42,
            slot_id: 1,
            op: 1,
            status: 2,
            r#type: 1,
        }
        .encode_to_vec(),
    );
    assert_eq!(read::<Sc21210>(&mut auth).result, 0);
    common::send(
        &mut auth,
        21211,
        3,
        &Cs21211 {
            island_id: id,
            sync_ob_list: vec![PbSyncObject {
                id,
                ..Default::default()
            }],
        }
        .encode_to_vec(),
    );
    common::send(
        &mut auth,
        21209,
        4,
        &Cs21209 {
            island_id: id,
            obj_id: 42,
            slot_id: 1,
            op: 0,
            status: 2,
            r#type: 1,
        }
        .encode_to_vec(),
    );
    assert_eq!(read::<Sc21210>(&mut auth).result, 0);
    let document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert!(document["island_presence"]["object"].is_null());
    assert!(
        !document["island_presence"]["sync"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    common::send(
        &mut auth,
        21204,
        5,
        &Cs21204 { island_id: id }.encode_to_vec(),
    );
    assert_eq!(read::<Sc21205>(&mut auth).result, 0);
    let document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert!(document.get("island_presence").is_none());
    drop(auth);
    drop(server);
}
