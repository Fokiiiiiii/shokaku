#[allow(dead_code)]
mod common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs18201, Cs18203, Sc18202, Sc18204},
    protocol::read_frame,
};

#[test]
fn collection_page_and_self_rank_agree() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let commander = snapshot.authenticated_profile(190001).unwrap().commander_id;
    let (server, state_path, unauth, mut auth) = common::start(&path, &snapshot);
    drop(unauth);
    common::login(&mut auth);
    common::send(
        &mut auth,
        18201,
        1,
        &Cs18201 {
            page: 1,
            r#type: 2,
            act_id: None,
        }
        .encode_to_vec(),
    );
    let list = Sc18202::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
        .unwrap()
        .list;
    common::send(
        &mut auth,
        18203,
        2,
        &Cs18203 {
            r#type: 2,
            act_id: None,
        }
        .encode_to_vec(),
    );
    let own = Sc18204::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!((list[0].user_id, list[0].point), (commander, own.point));
    assert_eq!(own.rank, 1);
    drop((auth, server));
    std::fs::remove_file(state_path).unwrap();
}
