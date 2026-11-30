use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{
        Cs19107, Cs19109, Cs19111, Cs19113, Cs19119, Cs19121, Cs19127, Sc19108, Sc19110, Sc19112,
        Sc19114, Sc19120, Sc19122, Sc19128,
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

    let collect = Cs19119 {
        theme_id: theme.id.clone(),
        upload_time: theme.upload_time,
    }
    .encode_to_vec();
    let like = Cs19121 {
        theme_id: theme.id.clone(),
        upload_time: theme.upload_time,
    }
    .encode_to_vec();
    for (index, expected) in [(4, 0), (5, 1)] {
        common::send(&mut auth, 19119, index, &collect);
        let frame = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!(
            Sc19120::decode(frame.payload.as_slice()).unwrap().result,
            expected
        );
        common::send(&mut auth, 19121, index, &like);
        let frame = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!(
            Sc19122::decode(frame.payload.as_slice()).unwrap().result,
            expected
        );
    }
    drop((auth, unauth, server));
    let (server, unauth, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);
    let detail = Cs19113 {
        theme_id: theme.id.clone(),
    }
    .encode_to_vec();
    common::send(&mut auth, 19113, 6, &detail);
    let frame = read_frame(&mut auth).unwrap().unwrap();
    let info = Sc19114::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(info.result, 0);
    assert!(info.has_fav && info.has_like);
    assert_eq!((info.theme.fav_count, info.theme.like_count), (1, 1));
    common::send(
        &mut auth,
        19127,
        7,
        &Cs19127 { theme_id: theme.id }.encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(Sc19128::decode(frame.payload.as_slice()).unwrap().result, 0);
    common::send(&mut auth, 19113, 8, &detail);
    let frame = read_frame(&mut auth).unwrap().unwrap();
    let info = Sc19114::decode(frame.payload.as_slice()).unwrap();
    assert!(!info.has_fav && info.has_like);
    assert_eq!(info.theme.fav_count, 0);
    drop((auth, unauth, server));
    std::fs::remove_file(state_path).unwrap();
}
