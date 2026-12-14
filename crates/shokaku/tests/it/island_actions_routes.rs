use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{
        Cs21002, Cs21004, Cs21008, Cs21010, Cs21200, Cs21202, Sc21003, Sc21005, Sc21009, Sc21011,
        Sc21201, Sc21203,
    },
    protocol::read_frame,
};

fn read<T: Message + Default>(stream: &mut std::net::TcpStream) -> T {
    T::decode(read_frame(stream).unwrap().unwrap().payload.as_slice()).unwrap()
}

#[test]
fn island_actions_persist_and_validate() {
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
        21002,
        1,
        &Cs21002 {
            open_flag: vec![1, 4],
            close_flag: vec![],
        }
        .encode_to_vec(),
    );
    assert_eq!(read::<Sc21003>(&mut auth).result, 0);
    common::send(
        &mut auth,
        21002,
        2,
        &Cs21002 {
            open_flag: vec![8],
            close_flag: vec![],
        }
        .encode_to_vec(),
    );
    assert_ne!(read::<Sc21003>(&mut auth).result, 0);
    common::send(
        &mut auth,
        21004,
        3,
        &Cs21004 {
            name: "青い島".into(),
            r#type: 2,
        }
        .encode_to_vec(),
    );
    assert_eq!(read::<Sc21005>(&mut auth).ret, 0);
    common::send(&mut auth, 21008, 4, &Cs21008 { r#type: 0 }.encode_to_vec());
    let first = read::<Sc21009>(&mut auth);
    assert_eq!(first.result, 0);
    common::send(&mut auth, 21008, 5, &Cs21008 { r#type: 0 }.encode_to_vec());
    let second = read::<Sc21009>(&mut auth);
    assert_eq!(second.result, 0);
    assert_ne!(first.invite_code, second.invite_code);
    common::send(&mut auth, 21008, 6, &Cs21008 { r#type: 0 }.encode_to_vec());
    assert_ne!(read::<Sc21009>(&mut auth).result, 0);
    common::send(
        &mut auth,
        21200,
        7,
        &Cs21200 { island_id: id }.encode_to_vec(),
    );
    let mut island: Sc21201 = read(&mut auth);
    for (code, result) in [(&first.invite_code, 1), (&second.invite_code, 0)] {
        common::send(
            &mut auth,
            21202,
            8,
            &Cs21202 {
                island_id: 0,
                code: Some(code.clone()),
            }
            .encode_to_vec(),
        );
        let reply: Sc21203 = read(&mut auth);
        assert_eq!(reply.result, result);
        if result == 0 {
            assert_eq!(reply.island_id, id);
            assert_eq!(reply.player_list[0].id, id);
        }
    }
    let other_id = id + 1;
    common::send(
        &mut auth,
        21200,
        9,
        &Cs21200 {
            island_id: other_id,
        }
        .encode_to_vec(),
    );
    let overview: Sc21201 = read(&mut auth);
    assert_eq!(overview.island.public_data.id, other_id);
    assert!(overview.island.private_data.is_none());
    assert_eq!(island.island.public_data.flag_list, vec![1, 4]);
    assert_eq!(island.island.public_data.name, "青い島");
    assert_eq!(
        island.island.private_data.as_ref().unwrap().invite_code,
        second.invite_code
    );
    drop(auth);
    drop(server);
    island.island.public_data.prosperity = 300;
    let mut document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    document["island"]["snapshot"] = serde_json::to_value(island.encode_to_vec()).unwrap();
    crate::support::state::write(&state_path, serde_json::to_vec(&document).unwrap()).unwrap();
    let data = common::gamedata_dir();
    std::fs::write(
        data.join("island_prosperity.json"),
        r#"{"1":{"prosperity":300,"award_display":[[41,1,200]]}}"#,
    )
    .unwrap();
    for attempt in 0..2 {
        let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
        common::login(&mut auth);
        common::send(&mut auth, 21010, 8, &Cs21010 { level: 1 }.encode_to_vec());
        let response: Sc21011 = read(&mut auth);
        assert_eq!(response.ret, attempt);
        if attempt == 0 {
            assert_eq!(response.drop_list[0].number, 200);
        }
        common::send(
            &mut auth,
            21200,
            9,
            &Cs21200 { island_id: id }.encode_to_vec(),
        );
        let saved: Sc21201 = read(&mut auth);
        assert_eq!(saved.island.public_data.name, "青い島");
        assert_eq!(saved.island.public_data.prosperity_rewarded, vec![1]);
        assert_eq!(saved.island.private_data.unwrap().item_list[0].num, 200);
        drop(auth);
        drop(server);
    }
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}
