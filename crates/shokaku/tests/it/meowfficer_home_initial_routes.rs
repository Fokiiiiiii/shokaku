use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs25026, Sc25027},
    protocol::read_frame,
};

#[test]
fn initial_cat_home_is_level_one_and_persisted() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, _, mut client) = common::start(&path, &snapshot);
    common::login(&mut client);
    common::send(
        &mut client,
        25026,
        1,
        &Cs25026 { r#type: 0 }.encode_to_vec(),
    );
    let response = read_frame(&mut client).unwrap().unwrap();
    let home = Sc25027::decode(response.payload.as_slice()).unwrap();
    assert_eq!(home.level, 1);
    assert_eq!(home.slots.len(), 8);
    assert!(
        home.slots
            .iter()
            .all(|slot| slot.style == 1 && slot.op_flag == 7)
    );
    let document: shokaku::player::document::PlayerDocument =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(document.meowfficer.unwrap().home.unwrap().level, 1);
    drop(server);
    std::fs::remove_file(state_path).unwrap();
}
