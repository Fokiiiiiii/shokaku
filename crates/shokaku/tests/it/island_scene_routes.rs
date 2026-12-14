use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{
        Cs21200, Cs21204, Cs21213, Cs21215, Cs21229, Cs21230, PbPlayerPosRecord, PbVector3,
        Sc21201, Sc21205, Sc21214, Sc21231,
    },
    protocol::read_frame,
};

fn read<T: Message + Default>(stream: &mut std::net::TcpStream) -> T {
    T::decode(read_frame(stream).unwrap().unwrap().payload.as_slice()).unwrap()
}

#[test]
fn island_scene_entry_heartbeat_position_and_reconnect() {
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
        21213,
        1,
        &Cs21213 {
            island_id: id,
            map_id: 1004,
        }
        .encode_to_vec(),
    );
    assert_eq!(read::<Sc21214>(&mut auth).result, 0);
    let before = crate::support::state::read(&state_path).unwrap();
    let doc: serde_json::Value = serde_json::from_slice(&before).unwrap();
    assert!(doc["island_presence"].get("heartbeat").is_none());
    common::send(
        &mut auth,
        21215,
        2,
        &Cs21215 { island_id: id }.encode_to_vec(),
    );
    common::send(
        &mut auth,
        21230,
        3,
        &Cs21230 { island_id: id }.encode_to_vec(),
    );
    assert_eq!(read::<Sc21231>(&mut auth).result, 0);
    assert_eq!(crate::support::state::read(&state_path).unwrap(), before);
    let position = PbPlayerPosRecord {
        map_id: 1004,
        position: PbVector3 {
            x: 1.0,
            y: 2.0,
            z: 3.0,
        },
        rotation: PbVector3 {
            x: 0.0,
            y: 90.0,
            z: 0.0,
        },
    };
    common::send(
        &mut auth,
        21229,
        3,
        &Cs21229 {
            island_id: id,
            player_position: position.clone(),
        }
        .encode_to_vec(),
    );
    common::send(
        &mut auth,
        21230,
        4,
        &Cs21230 { island_id: id }.encode_to_vec(),
    );
    assert_eq!(read::<Sc21231>(&mut auth).result, 0);
    common::send(
        &mut auth,
        21200,
        5,
        &Cs21200 { island_id: id }.encode_to_vec(),
    );
    assert_eq!(read::<Sc21201>(&mut auth).player_position, position);
    common::send(
        &mut auth,
        21204,
        6,
        &Cs21204 { island_id: id }.encode_to_vec(),
    );
    assert_eq!(read::<Sc21205>(&mut auth).result, 0);
    common::send(
        &mut auth,
        21230,
        7,
        &Cs21230 { island_id: id }.encode_to_vec(),
    );
    assert_ne!(read::<Sc21231>(&mut auth).result, 0);
    drop((auth, server));
    std::fs::remove_file(&state_path).unwrap();
    std::fs::remove_file(state_path.with_extension("redb.lock")).unwrap();
}
