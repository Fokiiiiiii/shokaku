#[allow(dead_code)]
mod common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{
        Commandersinfo, Cs25020, Cs25022, Cs25024, Sc25001, Sc25021, Sc25023, Sc25025, Sc25039,
    },
    protocol::read_frame,
};

#[test]
fn cat_names_and_presets_persist_over_relogin() {
    let Some(snapshot) = common::rewrite_fixture_custom(10, 2, false, |_| {}) else {
        return;
    };
    let profile = Snapshot::load(&snapshot, Region::Jp, 190001)
        .unwrap()
        .authenticated_profile(190001)
        .unwrap();
    let root = std::env::temp_dir().join(format!("shokaku-cat-fleet-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let state = root.join("state.json");
    std::fs::write(&state, serde_json::json!({"region":"JP", "account_id":190001, "commander_id":profile.commander_id, "exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]}, "guild_membership":"not_joined", "meowfficer":{"commanders":{"9":{"template_id":1,"level":1,"exp":0,"is_locked":0,"ability_time":0,"used_pt":0,"name":"","rename_time":0,"home_clean_time":null,"home_play_time":null,"home_feed_time":null}}}}).to_string()).unwrap();
    let (server, _, mut client) = common::launch(&snapshot, &state, None);
    common::login(&mut client);
    common::send(
        &mut client,
        25020,
        3,
        &Cs25020 {
            name: "みけ".into(),
            commanderid: 9,
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut client).unwrap().unwrap();
    assert_eq!(Sc25021::decode(frame.payload.as_slice()).unwrap().result, 0);
    let frame = read_frame(&mut client).unwrap().unwrap();
    assert_eq!(frame.packet_id, 25039);
    assert_eq!(
        Sc25039::decode(frame.payload.as_slice())
            .unwrap()
            .commander_list[0]
            .name,
        "みけ"
    );
    common::send(
        &mut client,
        25022,
        4,
        &Cs25022 {
            id: 1,
            commandersid: vec![Commandersinfo { pos: 2, id: 9 }],
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut client).unwrap().unwrap();
    assert_eq!(Sc25023::decode(frame.payload.as_slice()).unwrap().result, 0);
    common::send(
        &mut client,
        25024,
        5,
        &Cs25024 {
            id: 1,
            name: "猫隊".into(),
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut client).unwrap().unwrap();
    assert_eq!(Sc25025::decode(frame.payload.as_slice()).unwrap().result, 0);
    drop(client);
    drop(server);
    let saved: shokaku::player::document::PlayerDocument =
        serde_json::from_slice(&std::fs::read(&state).unwrap()).unwrap();
    let snap = Snapshot::load(&snapshot, Region::Jp, 190001).unwrap();
    let request = shokaku::protocol::Frame {
        packet_id: 11001,
        packet_index: 1,
        marker: 0,
        payload: vec![8, 1],
    };
    let output =
        shokaku::login::projection::project(&snap, 190001, &request, &saved, 1800000000).unwrap();
    let mut input = output.as_slice();
    let payload = loop {
        let frame = read_frame(&mut input).unwrap().unwrap();
        if frame.packet_id == 25001 {
            break frame;
        }
    };
    let cats = Sc25001::decode(payload.payload.as_slice()).unwrap();
    assert_eq!(cats.commanders[0].name, "みけ");
    assert_eq!(cats.presets[0].name, "猫隊");
    assert_eq!(
        (
            cats.presets[0].commandersid[0].pos,
            cats.presets[0].commandersid[0].id
        ),
        (2, 9)
    );
    std::fs::remove_file(snapshot).unwrap();
    std::fs::remove_dir_all(root).unwrap();
}
