#[allow(dead_code)]
mod common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs18203, Cs19006, Cs19026, Cs19101, Sc18204, Sc19001, Sc19007, Sc19027, Sc19102},
    protocol::read_frame,
};

#[test]
fn rank_self_dorm_settlement_and_visit_have_client_responses() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let (server, state_path, unauth, mut auth) = common::start(&path, &snapshot);
    drop(unauth);
    common::login(&mut auth);

    common::send(
        &mut auth,
        18203,
        30,
        &Cs18203 {
            r#type: 2,
            act_id: None,
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((frame.packet_id, frame.packet_index), (18204, 30));
    assert!(Sc18204::decode(frame.payload.as_slice()).unwrap().rank <= 1);

    common::send(
        &mut auth,
        18203,
        31,
        &Cs18203 {
            r#type: 1,
            act_id: None,
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(Sc18204::decode(frame.payload.as_slice()).unwrap().point, 0);

    common::send(
        &mut auth,
        19006,
        32,
        &Cs19006 {
            furniture_id: Vec::new(),
            currency: 6,
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(Sc19007::decode(frame.payload.as_slice()).unwrap().result, 1);

    common::send(&mut auth, 19026, 33, &Cs19026 { r#type: 0 }.encode_to_vec());
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((frame.packet_id, frame.packet_index), (19027, 33));
    assert!(
        Sc19027::decode(frame.payload.as_slice())
            .unwrap()
            .next_timestamp
            > 0
    );

    common::send(
        &mut auth,
        19101,
        34,
        &Cs19101 {
            user_id: profile.commander_id,
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((frame.packet_id, frame.packet_index), (19102, 34));
    let visit = Sc19102::decode(frame.payload.as_slice()).unwrap();
    let own = Sc19001::decode(snapshot.payload(19001).unwrap()).unwrap();
    assert_eq!(visit.lv, own.lv);
    assert_eq!(visit.furniture_put_list, own.furniture_put_list);

    common::send(
        &mut auth,
        19101,
        35,
        &Cs19101 {
            user_id: profile.commander_id + 1,
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((frame.packet_id, frame.packet_index), (19102, 35));
    assert_eq!(
        Sc19102::decode(frame.payload.as_slice()).unwrap(),
        Sc19102::default()
    );

    drop((auth, server));
    std::fs::remove_file(state_path).unwrap();
}
