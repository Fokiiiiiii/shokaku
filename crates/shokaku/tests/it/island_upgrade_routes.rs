use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs21000, Cs21200, Sc21001, Sc21201},
    protocol::read_frame,
};

#[test]
fn island_upgrade_persists_and_cannot_repeat_without_experience() {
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
        21200,
        1,
        &Cs21200 { island_id: id }.encode_to_vec(),
    );
    let mut island =
        Sc21201::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    drop(auth);
    drop(server);
    island.island.public_data.exp = 50;
    let mut document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    document["island"]["snapshot"] = serde_json::to_value(island.encode_to_vec()).unwrap();
    crate::support::state::write(&state_path, serde_json::to_vec(&document).unwrap()).unwrap();
    let data = common::gamedata_dir();
    std::fs::write(
        data.join("island_level.json"),
        r#"{"1":{"island_exp":50},"2":{"island_exp":100}}"#,
    )
    .unwrap();
    for attempt in 0..2 {
        let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
        common::login(&mut auth);
        common::send(&mut auth, 21000, 2, &Cs21000 { r#type: 0 }.encode_to_vec());
        let result =
            Sc21001::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
        assert_eq!(result.ret, attempt);
        common::send(
            &mut auth,
            21200,
            3,
            &Cs21200 { island_id: id }.encode_to_vec(),
        );
        let saved =
            Sc21201::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
        assert_eq!(
            (saved.island.public_data.level, saved.island.public_data.exp),
            (2, 0)
        );
        drop(auth);
        drop(server);
    }
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}
