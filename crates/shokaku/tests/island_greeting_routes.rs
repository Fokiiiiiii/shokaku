#[allow(dead_code)]
mod common;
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
fn island_greeting_animation_and_award_persist() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let base = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let id = base.authenticated_profile(190001).unwrap().commander_id;
    let (server, _, _, mut auth) = common::start(&path, &base);
    common::login(&mut auth);
    common::send(
        &mut auth,
        21700,
        1,
        &Cs21700 {
            island_id: id,
            target_id: 0,
            action_id: 1,
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((frame.packet_id, frame.packet_index), (21701, 0));
    assert_eq!(
        Sc21701::decode(frame.payload.as_slice()).unwrap().player_id,
        id
    );
    let request = Cs21702 {
        npc_id: 7,
        action_feedback_id: 101,
        ship_id: 0,
    }
    .encode_to_vec();
    common::send(&mut auth, 21702, 2, &request);
    let response: Sc21703 = read(&mut auth);
    assert_eq!(response.result, 0);
    assert_eq!(response.drop_list[0].number, 100);
    common::send(&mut auth, 21702, 3, &request);
    assert_ne!(read::<Sc21703>(&mut auth).result, 0);
    common::send(
        &mut auth,
        21200,
        4,
        &Cs21200 { island_id: id }.encode_to_vec(),
    );
    let snapshot: Sc21201 = read(&mut auth);
    let private = snapshot.island.private_data.unwrap();
    assert_eq!(private.action_feedback_npc_list, vec![7]);
    assert_eq!(
        private
            .item_list
            .iter()
            .find(|item| item.id == 1)
            .unwrap()
            .num,
        100
    );
    drop(auth);
    drop(server);
}
