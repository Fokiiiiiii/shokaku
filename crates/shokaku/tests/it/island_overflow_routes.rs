use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs21006, Cs21200, PbIslandItem, Sc21007, Sc21201},
    protocol::read_frame,
};

#[test]
fn island_overflow_transfer_persists_across_reconnect() {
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
    island.island.private_data.as_mut().unwrap().item_list_cache =
        vec![PbIslandItem { id: 42, num: 5 }];
    let mut document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    document["island"]["snapshot"] = serde_json::to_value(island.encode_to_vec()).unwrap();
    crate::support::state::write(&state_path, serde_json::to_vec(&document).unwrap()).unwrap();
    let data = common::gamedata_dir();
    std::fs::write(
        data.join("island_storage_level.json"),
        r#"{"1":{"capacity":1}}"#,
    )
    .unwrap();
    std::fs::write(
        data.join("island_item_data_template.json"),
        r#"{"42":{"type":1,"group_max":0,"rarity":1}}"#,
    )
    .unwrap();
    for attempt in 0..2 {
        let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
        common::login(&mut auth);
        common::send(&mut auth, 21006, 2, &Cs21006 { r#type: 0 }.encode_to_vec());
        let result =
            Sc21007::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
        assert_eq!(result.result, 0);
        assert_eq!(result.item_list.len(), if attempt == 0 { 1 } else { 0 });
        common::send(
            &mut auth,
            21200,
            3,
            &Cs21200 { island_id: id }.encode_to_vec(),
        );
        let saved =
            Sc21201::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
        let private = saved.island.private_data.unwrap();
        assert_eq!(private.item_list, vec![PbIslandItem { id: 42, num: 5 }]);
        assert!(private.item_list_cache.is_empty());
        drop(auth);
        drop(server);
    }
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}
