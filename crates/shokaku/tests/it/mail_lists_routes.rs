use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};

#[test]
fn gm_mail_is_received_claimed_once_and_deleted() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let data = common::gamedata_dir();
    let item_path = data.join("item_data_statistics.json");
    std::fs::write(&item_path, r#"{"123":{"name":"Test Material"}}"#).unwrap();
    let (server, unauth, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    common::send(
        &mut auth,
        50105,
        12,
        &Cs50105 {
            id: 114154,
            content: "/mail send Test Material 3".into(),
        }
        .encode_to_vec(),
    );
    let acknowledgment = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(
        (acknowledgment.packet_id, acknowledgment.packet_index),
        (50106, 12)
    );
    let notice = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(notice.packet_id, 30001);
    let counts = Sc30001::decode(notice.payload.as_slice()).unwrap();
    assert_eq!((counts.total_number, counts.unread_number), (1, 1));
    assert_eq!(read_frame(&mut auth).unwrap().unwrap().packet_id, 50104);
    common::send(
        &mut auth,
        30002,
        13,
        &Cs30002 {
            r#type: 1,
            index_begin: 1,
            index_end: 1,
        }
        .encode_to_vec(),
    );
    let received = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(received.packet_id, 30003);
    let mails = Sc30003::decode(received.payload.as_slice())
        .unwrap()
        .mail_list;
    let [mail] = mails.as_slice() else {
        panic!("expected one mail")
    };
    assert_eq!(mail.attach_flag, 1);
    assert_eq!(
        mail.attachment_list,
        vec![Dropinfo {
            r#type: 2,
            id: 123,
            number: 3
        }]
    );
    for (index, cmd) in [(14, 5), (15, 5), (16, 4)] {
        common::send(
            &mut auth,
            30006,
            index,
            &Cs30006 {
                cmd,
                match_list: vec![],
            }
            .encode_to_vec(),
        );
        let response = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!((response.packet_id, response.packet_index), (30007, index));
        let response = Sc30007::decode(response.payload.as_slice()).unwrap();
        assert_eq!(
            response.mail_id_list,
            if index == 15 { vec![] } else { vec![mail.id] }
        );
        assert_eq!(
            response.drop_list,
            if index == 14 {
                mail.attachment_list.clone()
            } else {
                vec![]
            }
        );
    }
    drop((auth, unauth, server));
    let saved: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(saved["mailbox"]["inbox"], serde_json::json!({}));
    std::fs::remove_file(state_path).unwrap();
    for file in [
        "gameset.json",
        "ship_data_statistics.json",
        "item_data_statistics.json",
        "ship_data_template.json",
        "ship_skin_template.json",
    ] {
        std::fs::remove_file(data.join(file)).unwrap();
    }
    std::fs::remove_dir(data).unwrap();
}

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
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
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
    crate::support::state::write(&state_path, serde_json::to_vec(&doc).unwrap()).unwrap();
    let (server, unauth, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);
    for (kind, begin, end, expected) in [
        (
            1,
            2,
            2,
            vec![MailInfo {
                attach_flag: 2,
                ..second.clone()
            }],
        ),
        (
            2,
            0,
            0,
            vec![MailInfo {
                attach_flag: 2,
                ..second.clone()
            }],
        ),
        (
            3,
            0,
            0,
            vec![MailInfo {
                attach_flag: 2,
                ..second.clone()
            }],
        ),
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
