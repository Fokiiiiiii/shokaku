use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};
fn read<T: Message + Default>(s: &mut std::net::TcpStream) -> T {
    T::decode(read_frame(s).unwrap().unwrap().payload.as_slice()).unwrap()
}
#[test]
fn island_dress_routes_persist() {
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
    let mut s: Sc21201 = read(&mut auth);
    drop(auth);
    drop(server);
    s.island.public_data.ship_sys.ship_list.push(PbIslandShip {
        id: 2,
        ..Default::default()
    });
    s.island
        .public_data
        .ship_sys
        .had_dress
        .push(PbIslandDressNum {
            id: 10,
            num: 1,
            read: 1,
            time: 0,
        });
    s.island
        .public_data
        .ship_sys
        .skin_list
        .push(PbIslandShipSkin {
            ship_id: 2,
            skin_list: vec![PbIslandSkin {
                id: 50,
                color_id: 0,
                color_list: vec![],
            }],
        });
    let private = s.island.private_data.as_mut().unwrap();
    private.item_list.push(PbIslandItem { id: 3, num: 2 });
    private.user_dress.had_dress.push(PbIslandDressUser {
        id: 20,
        state: 1,
        color: 0,
        color_list: vec![],
    });
    let mut doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    doc["island"]["snapshot"] = serde_json::to_value(s.encode_to_vec()).unwrap();
    crate::support::state::write(&state_path, serde_json::to_vec(&doc).unwrap()).unwrap();
    let data = common::gamedata_dir();
    std::fs::write(data.join("island_dress_template.json"), r#"{"10":{"belongto":2,"type":1,"related_dress":0},"20":{"belongto":1,"type":6,"related_dress":0}}"#).unwrap();
    std::fs::write(
        data.join("island_dress_colordiff_template.json"),
        r#"{"30":{"belongto_dress":20,"cost":[[3,1]]}}"#,
    )
    .unwrap();
    std::fs::write(
        data.join("island_skin_colordiff_template.json"),
        r#"{"40":{"skin_group":50,"cost":[[3,1]]}}"#,
    )
    .unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    common::send(
        &mut auth,
        21619,
        2,
        &Cs21619 {
            ship_id: 2,
            color_id: 40,
        }
        .encode_to_vec(),
    );
    assert_eq!(read::<Sc21620>(&mut auth).result, 0);
    common::send(
        &mut auth,
        21617,
        3,
        &Cs21617 {
            ship_id: 2,
            unload_dress: vec![],
            dress_list: vec![PbIslandShipWear {
                ship_id: 0,
                dress_id: 10,
            }],
            skin_id: 50,
            color_id: 40,
        }
        .encode_to_vec(),
    );
    assert_eq!(read::<Sc21618>(&mut auth).result, 0);
    common::send(
        &mut auth,
        21628,
        4,
        &Cs21628 {
            id: 0,
            color_id: 30,
        }
        .encode_to_vec(),
    );
    assert_eq!(read::<Sc21629>(&mut auth).result, 0);
    common::send(
        &mut auth,
        21626,
        5,
        &Cs21626 {
            island_id: id,
            dress_list: vec![PbIslandCurDress { r#type: 6, id: 20 }],
            color_list: vec![PbDressColor { id: 20, color: 30 }],
        }
        .encode_to_vec(),
    );
    assert_eq!(read::<Sc21627>(&mut auth).result, 0);
    drop(auth);
    drop(server);
    let (_server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    common::send(
        &mut auth,
        21200,
        6,
        &Cs21200 { island_id: id }.encode_to_vec(),
    );
    let saved: Sc21201 = read(&mut auth);
    assert_eq!(saved.island.public_data.ship_sys.wear_list[0].dress_id, 10);
    assert_eq!(
        saved.island.public_data.ship_sys.skin_list[0].skin_list[0].color_id,
        40
    );
    assert_eq!(
        saved.island.private_data.unwrap().user_dress.had_dress[0].color,
        30
    );
}
