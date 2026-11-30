use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};
fn read<T: Message + Default>(stream: &mut std::net::TcpStream) -> T {
    T::decode(read_frame(stream).unwrap().unwrap().payload.as_slice()).unwrap()
}
#[test]
fn island_wild_routes_persist() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let base = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let id = base.authenticated_profile(190001).unwrap().commander_id;
    let (server, state_path, _, auth) = common::start(&path, &base);
    drop(auth);
    drop(server);
    let data = common::gamedata_dir();
    std::fs::write(data.join("island_wild_gather.json"), r#"{"1":{"ability_id":0,"activity_id":0,"icon":"IslandProps/item_2606","object_list":[100],"show":1},"3":{"ability_id":0,"activity_id":0,"icon":"IslandProps/item_2606","object_list":[100],"show":3},"1025":{"ability_id":0,"activity_id":990029,"icon":"IslandProps/item_2606","object_list":[100],"show":1},"1026":{"ability_id":0,"activity_id":990030,"icon":"IslandProps/item_2606","object_list":[100],"show":1}}"#).unwrap();
    std::fs::write(data.join("activity_template.json"), r#"{"990029":{"type":5003,"time":["timer",[[2025,1,1],[0,0,0]],[[2099,1,1],[0,0,0]]]},"990030":{"type":5003,"time":["timer",[[2000,1,1],[0,0,0]],[[2001,1,1],[0,0,0]]]}}"#).unwrap();
    std::fs::write(
        data.join("island_collect_fragment.json"),
        r#"{"2":{"collection_id":3,"task":0,"object_list":[101],"show":1},"4":{"collection_id":5,"task":0,"object_list":[102],"show":3}}"#,
    )
    .unwrap();
    std::fs::write(
        data.join("island_world_objects.json"),
        r#"{"100":{"mapId":9},"101":{"mapId":9},"102":{"mapId":9}}"#,
    )
    .unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    common::send(
        &mut auth,
        21213,
        1,
        &Cs21213 {
            island_id: id,
            map_id: 9,
        }
        .encode_to_vec(),
    );
    let map: Sc21214 = read(&mut auth);
    assert_eq!(
        map.gather_list
            .iter()
            .map(|entry| entry.id)
            .collect::<Vec<_>>(),
        vec![1, 3, 1025]
    );
    assert_eq!(map.fragment_list.len(), 2);
    common::send(
        &mut auth,
        21524,
        2,
        &Cs21524 {
            island_id: id,
            gather_id: 1,
        }
        .encode_to_vec(),
    );
    assert_eq!(read::<Sc21525>(&mut auth).drop_list[0].id, 2606);
    for (gather_id, expected) in [(1025, 0), (1026, 1), (1025, 1)] {
        common::send(
            &mut auth,
            21524,
            2,
            &Cs21524 {
                island_id: id,
                gather_id,
            }
            .encode_to_vec(),
        );
        assert_eq!(read::<Sc21525>(&mut auth).result, expected);
    }
    common::send(
        &mut auth,
        21529,
        3,
        &Cs21529 {
            island_id: id,
            fragment_id: 2,
        }
        .encode_to_vec(),
    );
    assert_eq!(read::<Sc21530>(&mut auth).result, 0);
    common::send(
        &mut auth,
        21526,
        4,
        &Cs21526 {
            island_id: id,
            gather_id: 3,
        }
        .encode_to_vec(),
    );
    assert_eq!(read::<Sc21527>(&mut auth).result, 0);
    let payload = Cs21531 {
        island_id: id,
        fragment_id: 4,
    }
    .encode_to_vec();
    common::send(&mut auth, 21531, 5, &payload);
    assert_eq!(read::<Sc21532>(&mut auth).result, 0);
    drop(auth);
    drop(server);
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    common::send(
        &mut auth,
        21213,
        6,
        &Cs21213 {
            island_id: id,
            map_id: 9,
        }
        .encode_to_vec(),
    );
    let map: Sc21214 = read(&mut auth);
    assert_eq!(map.gather_list.iter().find(|x| x.id == 1).unwrap().state, 1);
    assert_eq!(map.fragment_list.len(), 1);
    drop(auth);
    drop(server);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}
