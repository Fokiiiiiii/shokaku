use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs21022, Cs21200, Sc21023, Sc21201},
    protocol::read_frame,
};

fn read<T: Message + Default>(stream: &mut std::net::TcpStream) -> T {
    T::decode(read_frame(stream).unwrap().unwrap().payload.as_slice()).unwrap()
}

#[test]
fn island_season_award_survives_restart() {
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
    let mut island: Sc21201 = read(&mut auth);
    drop(auth);
    drop(server);
    island.island.private_data.as_mut().unwrap().season.pt = 200;
    let mut doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    doc["island"]["snapshot"] = serde_json::to_value(island.encode_to_vec()).unwrap();
    crate::support::state::write(&state_path, serde_json::to_vec(&doc).unwrap()).unwrap();
    let data = common::gamedata_dir();
    std::fs::write(data.join("island_season.json"), r#"{"5":{"time":"always","shop_id":[],"target":[100,200],"ptaward_display":[[41,1,2],[45,2,3]]}}"#).unwrap();
    for attempt in 0..2 {
        let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
        common::login(&mut auth);
        common::send(
            &mut auth,
            21022,
            2,
            &Cs21022 { target_pt: 0 }.encode_to_vec(),
        );
        let result: Sc21023 = read(&mut auth);
        assert_eq!(result.result, attempt);
        if attempt == 0 {
            assert_eq!(result.drop_list.len(), 2);
        }
        common::send(
            &mut auth,
            21200,
            3,
            &Cs21200 { island_id: id }.encode_to_vec(),
        );
        let saved: Sc21201 = read(&mut auth);
        let private = saved.island.private_data.unwrap();
        assert_eq!(private.season.fetch_list, vec![100, 200]);
        assert_eq!(private.item_list[0].num, 2);
        assert_eq!(private.furniture_list[0].count, 3);
        drop(auth);
        drop(server);
    }
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}
