use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs11016, Cs11017, Cs11032, Dropinfo, Sc11003, Sc11018, Sc11033, Sc15001},
    protocol::read_frame,
};

#[test]
fn tutorial_requests_save_progress_across_restart() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, mut auth) = common::start(&path, &snapshot);
    common::login(&mut auth);
    common::send(
        &mut auth,
        11016,
        1,
        &Cs11016 {
            guide_index: 12,
            r#type: 1,
        }
        .encode_to_vec(),
    );
    common::send(
        &mut auth,
        11017,
        2,
        &Cs11017 { story_id: 2400001 }.encode_to_vec(),
    );
    let reply = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(reply.packet_id, 11018);
    assert_eq!(Sc11018::decode(reply.payload.as_slice()).unwrap().result, 0);
    common::send(
        &mut auth,
        11032,
        3,
        &Cs11032 {
            story_ids: vec![2400001, 2400002],
        }
        .encode_to_vec(),
    );
    let reply = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(reply.packet_id, 11033);
    assert_eq!(Sc11033::decode(reply.payload.as_slice()).unwrap().result, 0);
    drop((auth, unauth, server));
    let doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(doc["tutorial"]["new_guide"], 12);
    assert_eq!(
        doc["tutorial"]["stories"],
        serde_json::json!([2400001, 2400002])
    );
    let (server, unauth, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);
    common::send(
        &mut auth,
        11017,
        4,
        &Cs11017 { story_id: 2400001 }.encode_to_vec(),
    );
    assert_eq!(
        Sc11018::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    drop((server, unauth, auth));
    std::fs::remove_file(state_path).unwrap();
}

#[test]
fn story_reward_is_granted_once_and_restored_on_login() {
    const STORY: u32 = 7922;
    const IMPORTED_STORY: u32 = 7923;
    const ITEM: u32 = 20001;
    let Some(path) = common::rewrite_fixture_custom(30, 0, false, |player| {
        player.story_list.retain(|id| *id != STORY);
        player.story_list.push(IMPORTED_STORY);
    }) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let item_count = |payload: &[u8]| {
        Sc15001::decode(payload)
            .unwrap()
            .item_list
            .iter()
            .filter(|item| item.id == ITEM)
            .map(|item| item.count)
            .sum::<u32>()
    };
    let before = item_count(snapshot.payload(15001).unwrap());
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((auth, unauth, server));
    let gamedata = common::gamedata_dir();
    std::fs::write(
        gamedata.join("story_template.json"),
        r#"{"7922":{"drop_client":[[2,20001,5]]},"7923":{"drop_client":[[2,20001,5]]}}"#,
    )
    .unwrap();
    let read_story = |auth: &mut std::net::TcpStream, index, story_id| {
        common::send(auth, 11017, index, &Cs11017 { story_id }.encode_to_vec());
        let reply = read_frame(auth).unwrap().unwrap();
        assert_eq!((reply.packet_id, reply.packet_index), (11018, index));
        let reply = Sc11018::decode(reply.payload.as_slice()).unwrap();
        assert_eq!(reply.result, 0);
        reply.drop_list
    };
    let (server, unauth, mut auth) = common::launch(&path, &state_path, Some(&gamedata));
    common::login(&mut auth);
    assert!(read_story(&mut auth, 3, IMPORTED_STORY).is_empty());
    assert_eq!(
        read_story(&mut auth, 4, STORY),
        [Dropinfo {
            r#type: 2,
            id: ITEM,
            number: 5,
        }]
    );
    assert!(read_story(&mut auth, 5, STORY).is_empty());
    drop((auth, unauth, server));

    let (server, unauth, mut auth) = common::launch(&path, &state_path, Some(&gamedata));
    common::login(&mut auth);
    assert!(read_story(&mut auth, 3, STORY).is_empty());
    common::send(&mut auth, 11001, 4, &[8, 1]);
    let mut story_saved = false;
    loop {
        let frame = read_frame(&mut auth).unwrap().unwrap();
        if frame.packet_id == 11003 {
            story_saved = Sc11003::decode(frame.payload.as_slice())
                .unwrap()
                .story_list
                .contains(&STORY);
        }
        if frame.packet_id == 15001 {
            assert_eq!(item_count(&frame.payload), before + 5);
            break;
        }
    }
    assert!(story_saved);
    drop((auth, unauth, server));
    std::fs::remove_file(state_path.with_extension("redb.lock")).unwrap();
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_file(path).unwrap();
    std::fs::remove_file(gamedata.join("story_template.json")).unwrap();
    for entry in std::fs::read_dir(&gamedata).unwrap() {
        std::fs::remove_file(entry.unwrap().path()).unwrap();
    }
    std::fs::remove_dir(gamedata).unwrap();
}
