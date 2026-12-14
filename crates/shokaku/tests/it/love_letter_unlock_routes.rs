use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs12400, Cs12406, Sc12401, Sc12407},
    protocol::read_frame,
};

#[test]
fn love_letter_unlock_validates_order_and_survives_restart() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let mut document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    document["love_letter"] = serde_json::json!({"medals":{"42":{"exp":200,"level":1}},"letters":{},"converted_letters":{"42":[9]},"converted":[],"rewarded":[]});
    crate::support::state::write(&state_path, serde_json::to_vec(&document).unwrap()).unwrap();
    let data = common::gamedata_dir();
    std::fs::write(
        data.join("lover_letter_content.json"),
        r#"{"7":{"ship_group":42},"9":{"ship_group":42},"10":{"ship_group":43}}"#,
    )
    .unwrap();
    let (server, _, mut client) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut client);
    for (id, expected) in [(7, 1), (10, 1), (999, 1), (9, 0), (9, 1)] {
        common::send(&mut client, 12400, 1, &Cs12400 { id }.encode_to_vec());
        let frame = read_frame(&mut client).unwrap().unwrap();
        assert_eq!(frame.packet_id, 12401);
        assert_eq!(
            Sc12401::decode(frame.payload.as_slice()).unwrap().result,
            expected
        );
    }
    drop(server);
    let (server, _, mut client) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut client);
    common::send(
        &mut client,
        12406,
        2,
        &Cs12406 { r#type: 0 }.encode_to_vec(),
    );
    let frame = read_frame(&mut client).unwrap().unwrap();
    let response = Sc12407::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(response.letter_list[0].letter_id_list, [9, 9]);
    drop(server);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}
