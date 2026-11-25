#[allow(dead_code)]
mod common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs25026, Cs25032, Cs25036, Sc25027, Sc25033},
    protocol::read_frame,
};

#[test]
fn cat_home_style_and_scene_persist() {
    let Some(snapshot) = common::rewrite_fixture_custom(10, 2, false, |_| {}) else {
        return;
    };
    let profile = Snapshot::load(&snapshot, Region::Jp, 190001)
        .unwrap()
        .authenticated_profile(190001)
        .unwrap();
    let root = std::env::temp_dir().join(format!("shokaku-cat-home-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let state = root.join("state.json");
    let slots: Vec<_> = (1..=8).map(|id| serde_json::json!({"id":id,"op_flag":7,"exp_time":0,"commander_id":0,"style":1,"commander_level":null,"commander_exp":null,"cache_exp":42})).collect();
    std::fs::write(&state, serde_json::json!({"region":"JP","account_id":190001,"commander_id":profile.commander_id,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined","meowfficer":{"home":{"level":2,"exp":0,"clean":0,"slots":slots}}}).to_string()).unwrap();
    let (server, _, mut client) = common::launch(&snapshot, &state, None);
    common::login(&mut client);
    common::send(
        &mut client,
        25032,
        3,
        &Cs25032 {
            slotidx: 1,
            styleidx: 2,
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut client).unwrap().unwrap();
    assert_eq!(Sc25033::decode(frame.payload.as_slice()).unwrap().result, 0);
    common::send(
        &mut client,
        25036,
        0,
        &Cs25036 { is_open: 0 }.encode_to_vec(),
    );
    common::send(
        &mut client,
        25026,
        4,
        &Cs25026 { r#type: 0 }.encode_to_vec(),
    );
    let frame = read_frame(&mut client).unwrap().unwrap();
    let home = Sc25027::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(home.slots[0].style, 2);
    assert_eq!(home.slots[0].cache_exp, 0);
    drop(client);
    drop(server);
    let saved: shokaku::player::document::PlayerDocument =
        serde_json::from_slice(&std::fs::read(&state).unwrap()).unwrap();
    assert!(saved.meowfficer.unwrap().home.unwrap().scene_open);
    std::fs::remove_file(snapshot).unwrap();
    std::fs::remove_dir_all(root).unwrap();
}
