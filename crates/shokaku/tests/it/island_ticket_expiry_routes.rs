use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs21200, Cs21425, PbSpeedupKey, PbSpeedupTicket, Sc21201, Sc21426},
    protocol::read_frame,
};

#[test]
fn expired_ticket_removal_persists_and_rejects_invalid_requests() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, _, mut auth) = common::start(&path, &snapshot);
    common::login(&mut auth);
    common::send(
        &mut auth,
        21200,
        1,
        &Cs21200 { island_id: 190001 }.encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    let mut island = Sc21201::decode(frame.payload.as_slice()).unwrap();
    let expired = PbSpeedupKey {
        speed_id: 1,
        end_time: 1,
    };
    let forever = PbSpeedupKey {
        speed_id: 2,
        end_time: 0,
    };
    island.island.private_data.as_mut().unwrap().speed_tickets = vec![
        PbSpeedupTicket {
            key: expired.clone(),
            num: 2,
        },
        PbSpeedupTicket {
            key: forever.clone(),
            num: 1,
        },
    ];
    drop(auth);
    drop(server);
    let mut state: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    state["island"]["snapshot"] = serde_json::to_value(island.encode_to_vec()).unwrap();
    crate::support::state::write(&state_path, serde_json::to_vec(&state).unwrap()).unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);
    common::rejection_or_silence(&mut auth, 21425, &[10, 2, 8, 1]);
    for (keys, expected) in [
        (vec![expired.clone(), forever], 1),
        (vec![expired.clone()], 0),
        (vec![expired], 1),
    ] {
        common::send(
            &mut auth,
            21425,
            42,
            &Cs21425 { ticket_keys: keys }.encode_to_vec(),
        );
        let frame = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!((frame.packet_id, frame.packet_index), (21426, 42));
        assert_eq!(
            Sc21426::decode(frame.payload.as_slice()).unwrap().result,
            expected
        );
    }
    drop(auth);
    drop(server);
    let (server, _, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);
    common::send(
        &mut auth,
        21200,
        1,
        &Cs21200 { island_id: 190001 }.encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    let island = Sc21201::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(island.island.private_data.unwrap().speed_tickets.len(), 1);
    drop(auth);
    drop(server);
    std::fs::remove_file(state_path).unwrap();
}
