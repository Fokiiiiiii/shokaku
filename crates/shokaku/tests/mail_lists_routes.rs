#[allow(dead_code)]
mod common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};

#[test]
fn mail_lists_restore_page_filters_and_archive() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let mut doc: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
    let first = MailInfo {
        id: 1,
        date: 1,
        title: "first".into(),
        content: "body".into(),
        attachment_list: vec![Dropinfo {
            r#type: 1,
            id: 1,
            number: 5,
        }],
        attach_flag: 1,
        read_flag: 1,
        imp_flag: 0,
    };
    let second = MailInfo {
        id: 2,
        date: 2,
        title: "second".into(),
        content: "body".into(),
        attachment_list: vec![Dropinfo {
            r#type: 2,
            id: 123,
            number: 1,
        }],
        attach_flag: 1,
        read_flag: 2,
        imp_flag: 1,
    };
    let archived = MailSimpleInfo {
        id: 3,
        date: 3,
        title: "saved".into(),
        content: "body".into(),
        attachment_list: vec![],
    };
    doc["mailbox"] = serde_json::json!({"inbox": {"1": first.encode_to_vec(), "2": second.encode_to_vec()}, "archive": {"3": archived.encode_to_vec()}});
    std::fs::write(&state_path, serde_json::to_vec(&doc).unwrap()).unwrap();
    let (server, unauth, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);
    for (kind, begin, end, expected) in [
        (1, 2, 2, vec![second.clone()]),
        (2, 0, 0, vec![second.clone()]),
        (3, 0, 0, vec![second.clone()]),
        (1, 3, 8, vec![]),
    ] {
        common::send(
            &mut auth,
            30002,
            12,
            &Cs30002 {
                r#type: kind,
                index_begin: begin,
                index_end: end,
            }
            .encode_to_vec(),
        );
        let frame = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!((frame.packet_id, frame.packet_index), (30003, 12));
        assert_eq!(
            Sc30003::decode(frame.payload.as_slice()).unwrap().mail_list,
            expected
        );
    }
    common::send(
        &mut auth,
        30004,
        13,
        &Cs30004 {
            index_begin: 1,
            index_end: 20,
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(
        Sc30005::decode(frame.payload.as_slice()).unwrap().mail_list,
        vec![archived]
    );
    drop((auth, unauth, server));
    std::fs::remove_file(state_path).unwrap();
}
