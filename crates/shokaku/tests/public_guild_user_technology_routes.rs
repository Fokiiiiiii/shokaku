#[allow(dead_code)]
mod common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs60102, Cs62015, Sc60103, Sc62016},
    protocol::read_frame,
};

#[test]
fn guild_user_restores_upgraded_technology_after_restart() {
    let Some(path) = common::rewrite_fixture_custom(100, 0, false, |profile| {
        profile
            .resource_list
            .retain(|resource| !matches!(resource.r#type, 1 | 8));
        profile.resource_list.extend([
            shokaku::proto::Resource {
                r#type: 1,
                num: 150,
            },
            shokaku::proto::Resource { r#type: 8, num: 75 },
        ]);
    }) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let (server, unauth, mut auth) = common::launch(&path, &state_path, None);
    drop(unauth);
    common::login(&mut auth);
    common::send(&mut auth, 62015, 1, &Cs62015 { id: 2000 }.encode_to_vec());
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(
        Sc62016::decode(response.payload.as_slice()).unwrap().result,
        0
    );
    drop((server, auth));
    let (server, unauth, mut auth) = common::launch(&path, &state_path, None);
    drop(unauth);
    common::login(&mut auth);
    common::send(&mut auth, 60102, 2, &Cs60102 { r#type: 0 }.encode_to_vec());
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(response.packet_id, 60103);
    assert_eq!(
        Sc60103::decode(response.payload.as_slice())
            .unwrap()
            .user_info
            .tech_id,
        [2001]
    );
    drop((server, auth));
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_file(path).unwrap();
}
