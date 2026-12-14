use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs11710, Cs11714, Cs12011, Sc11711, Sc11715, Sc12012, Sc17001},
    protocol::read_frame,
};

#[test]
fn chat_skin_validates_and_survives_restart() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let group = 12001;
    let retrofit_skin = 12204;
    let (data, grant) = common::grant_fixture(&[group]);
    let mut grant_config: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&grant).unwrap()).unwrap();
    grant_config["retrofit"] = "none".into();
    std::fs::write(&grant, grant_config.to_string()).unwrap();
    let stat_path = data.join("ship_data_statistics.json");
    let mut stats: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&stat_path).unwrap()).unwrap();
    stats[(12_000 + group).to_string()]["rarity"] = 3.into();
    std::fs::write(stat_path, stats.to_string()).unwrap();
    let skin_path = data.join("ship_skin_template.json");
    let mut skins: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&skin_path).unwrap()).unwrap();
    skins[retrofit_skin.to_string()] =
        serde_json::json!({"name":"Retrofit","ship_group":group,"skin_type":2});
    std::fs::write(skin_path, skins.to_string()).unwrap();
    std::fs::write(
        data.join("ship_data_trans.json"),
        r#"{"12001":{"transform_list":[[[1,101]]]}}"#,
    )
    .unwrap();
    std::fs::write(
        data.join("transform_data_template.json"),
        r#"{"101":{"max_level":1,"skin_id":12204}}"#,
    )
    .unwrap();
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let mut document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    document["instagram_chat"] = serde_json::json!({"groups":{group.to_string():{"skin_id":0,"favorite":false,"current_topic":7,"topics":{"7":{"operation_time":10,"read":false,"replies":[]}}}}});
    crate::support::state::write(&state_path, serde_json::to_vec(&document).unwrap()).unwrap();
    let (server, _, mut client) =
        common::launch_with_grant(&path, &state_path, Some(&data), Some(&grant));
    common::login(&mut client);
    for (group_id, skin_id, expected) in [
        (group, u32::MAX, 1),
        (u32::MAX, 12201, 1),
        (group, 12203, 1),
        (group, retrofit_skin, 1),
        (group, 12201, 0),
    ] {
        common::send(
            &mut client,
            11714,
            1,
            &Cs11714 { group_id, skin_id }.encode_to_vec(),
        );
        let frame = read_frame(&mut client).unwrap().unwrap();
        assert_eq!(frame.packet_id, 11715);
        assert_eq!(
            Sc11715::decode(frame.payload.as_slice()).unwrap().result,
            expected
        );
    }
    common::send(
        &mut client,
        12011,
        2,
        &Cs12011 {
            ship_id: 1_200_000 + group,
            remould_id: 101,
            material_id: Vec::new(),
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut client).unwrap().unwrap();
    assert_eq!(frame.packet_id, 12012);
    assert_eq!(Sc12012::decode(frame.payload.as_slice()).unwrap().result, 0);
    common::send(
        &mut client,
        11714,
        3,
        &Cs11714 {
            group_id: group,
            skin_id: retrofit_skin,
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut client).unwrap().unwrap();
    assert_eq!(frame.packet_id, 11715);
    assert_eq!(Sc11715::decode(frame.payload.as_slice()).unwrap().result, 0);
    drop((client, server));
    let (server, _, mut client) =
        common::launch_with_grant(&path, &state_path, Some(&data), Some(&grant));
    common::login(&mut client);
    common::send(&mut client, 11001, 4, &[8, 1]);
    let mut collection = None;
    loop {
        let frame = read_frame(&mut client).unwrap().unwrap();
        if frame.packet_id == 17001 {
            collection = Some(Sc17001::decode(frame.payload.as_slice()).unwrap());
        }
        if frame.packet_id == 11002 {
            break;
        }
    }
    let collection = collection.unwrap();
    assert_eq!(
        collection
            .transform_list
            .iter()
            .filter(|&&id| id == group)
            .count(),
        1
    );
    assert_eq!(
        collection
            .ship_info_list
            .iter()
            .filter(|entry| entry.id == group)
            .count(),
        1
    );
    common::send(
        &mut client,
        11710,
        2,
        &Cs11710 { r#type: 0 }.encode_to_vec(),
    );
    let frame = read_frame(&mut client).unwrap().unwrap();
    assert_eq!(
        Sc11711::decode(frame.payload.as_slice()).unwrap().groups[0].skin_id,
        retrofit_skin
    );
    drop((client, server));
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}
