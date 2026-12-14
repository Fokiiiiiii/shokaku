use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs26060, Cs26062, Cs26064, Cs26066, NinjaInfo, Sc26061, Sc26063, Sc26065, Sc26067},
    protocol::read_frame,
};

#[test]
fn city_rebuild_gets_builds_recruits_and_upgrades_buffs() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let data_path = state_path.with_extension("data");
    std::fs::create_dir_all(&data_path).unwrap();
    for (name, value) in [
        ("gameset", "{}"),
        ("ship_data_statistics", "{}"),
        ("ship_skin_template", "{}"),
        ("item_data_statistics", "{}"),
        ("activity_template", r#"{"50116":{"type":129}}"#),
        (
            "activity_ninja_building",
            r#"{"101":{"type":2,"time":0,"cost":[8,65105,1],"pt_cost":[8,65103,200]},"102":{"type":1,"time":0,"cost":[8,65104,1],"pt_cost":[8,65103,0]}}"#,
        ),
        (
            "activity_ninja_city",
            r#"{"1":{"level":1,"include":[101],"buff":[5]},"2":{"level":2,"include":[102],"buff":[5]}}"#,
        ),
        (
            "activity_ninja_buff",
            r#"{"1001":{"id":1001,"group":1,"level":1,"basic_cost":5,"cost":"1.1"},"1002":{"id":1002,"group":1,"level":2,"basic_cost":5,"cost":"1.1"}}"#,
        ),
        ("activity_ninja_enemy", "{}"),
    ] {
        std::fs::write(data_path.join(format!("{name}.json")), value).unwrap();
    }
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data_path));
    common::login(&mut auth);

    common::send(
        &mut auth,
        26060,
        1,
        &Cs26060 { act_id: 50116 }.encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    let data = Sc26061::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(data.result, 0);
    let info: NinjaInfo = data.info.unwrap();
    assert_eq!((info.cur_level, info.pt.k), (1, 1_000));

    common::send(
        &mut auth,
        26064,
        2,
        &Cs26064 {
            act_id: 50116,
            building_id: 101,
        }
        .encode_to_vec(),
    );
    let built =
        Sc26065::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(built.result, 0);

    common::send(
        &mut auth,
        26062,
        3,
        &Cs26062 {
            act_id: 50116,
            roles: vec![101],
        }
        .encode_to_vec(),
    );
    let recruited =
        Sc26063::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(recruited.result, 0);

    common::send(
        &mut auth,
        26066,
        4,
        &Cs26066 {
            act_id: 50116,
            group: 1,
            count: 1,
        }
        .encode_to_vec(),
    );
    let buff = Sc26067::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(buff.result, 0);

    common::send(
        &mut auth,
        26060,
        5,
        &Cs26060 { act_id: 50116 }.encode_to_vec(),
    );
    let data = Sc26061::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    let info = data.info.unwrap();
    assert_eq!(info.cur_level, 1);
    assert_eq!(info.roles, vec![101]);
    assert_eq!(info.buffs, vec![1002]);

    common::send(
        &mut auth,
        26064,
        6,
        &Cs26064 {
            act_id: 50116,
            building_id: 102,
        }
        .encode_to_vec(),
    );
    let built =
        Sc26065::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(built.result, 0);
    common::send(
        &mut auth,
        26060,
        7,
        &Cs26060 { act_id: 50116 }.encode_to_vec(),
    );
    let data = Sc26061::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(data.info.unwrap().builds, vec![102]);

    let state: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(state["city_rebuild"]["cities"]["50116"]["pt"], 794);
    drop((auth, server));
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data_path).unwrap();
}
