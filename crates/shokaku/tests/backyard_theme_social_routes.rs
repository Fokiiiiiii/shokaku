#[allow(dead_code)]
mod common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{
        Cs19107, Cs19109, Cs19111, Cs19119, Cs19121, Sc19108, Sc19110, Sc19112, Sc19120, Sc19122,
    },
    protocol::read_frame,
};

#[test]
fn saved_theme_can_be_published_and_legacy_listed() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((unauth, auth, server));
    let (server, unauth, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);

    common::send(
        &mut auth,
        19109,
        1,
        &Cs19109 {
            pos: 1,
            name: "Room".to_owned(),
            furniture_put_list: vec![],
            icon_image_md5: "0123456789abcdef0123456789abcdef".to_owned(),
            image_md5: "abcdef0123456789abcdef0123456789".to_owned(),
        }
        .encode_to_vec(),
    );
    let response =
        Sc19110::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(response.result, 0);

    common::send(&mut auth, 19111, 2, &Cs19111 { pos: 1 }.encode_to_vec());
    let response =
        Sc19112::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(response.result, 0);

    common::send(&mut auth, 19107, 3, &Cs19107 { typ: 2 }.encode_to_vec());
    let response =
        Sc19108::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(response.result, 0);
    let theme = response.theme_list.into_iter().next().unwrap();
    assert!(theme.upload_time > 0);

    common::send(
        &mut auth,
        19119,
        4,
        &Cs19119 {
            theme_id: theme.id.clone(),
            upload_time: theme.upload_time,
        }
        .encode_to_vec(),
    );
    let response =
        Sc19120::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(response.result, 1);

    common::send(
        &mut auth,
        19121,
        5,
        &Cs19121 {
            theme_id: theme.id,
            upload_time: theme.upload_time,
        }
        .encode_to_vec(),
    );
    let response =
        Sc19122::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(response.result, 1);
    drop((auth, unauth, server));
    std::fs::remove_file(state_path).unwrap();
}
