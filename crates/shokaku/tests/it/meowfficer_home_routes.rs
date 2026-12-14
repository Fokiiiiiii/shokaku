use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs25026, Cs25032, Cs25036, Sc25027, Sc25033},
    protocol::read_frame,
};

#[test]
fn cat_home_closes_on_disconnect_and_same_process_reconnects() {
    let Some(snapshot) = common::rewrite_fixture_custom(10, 2, false, |_| {}) else {
        return;
    };
    let profile = Snapshot::load(&snapshot, Region::Jp, 190001)
        .unwrap()
        .authenticated_profile(190001)
        .unwrap();
    let root = crate::support::temp_dir().join(format!("shokaku-cat-home-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let state = root.join("state.json");
    let slots: Vec<_> = (1..=8).map(|id| serde_json::json!({"id":id,"op_flag":7,"exp_time":0,"commander_id":0,"style":1,"commander_level":null,"commander_exp":null,"cache_exp":42})).collect();
    crate::support::state::write(&state, serde_json::json!({"region":"JP","account_id":190001,"commander_id":profile.commander_id,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined","meowfficer":{"home":{"level":2,"exp":0,"clean":0,"slots":slots}}}).to_string()).unwrap();
    let (server, mut reconnect, mut client) = common::launch(&snapshot, &state, None);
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
    let opened: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state).unwrap()).unwrap();
    assert_eq!(opened["meowfficer"]["home"]["scene_open"], true);
    drop(client);
    let closed = (0..100).any(|_| {
        let saved: shokaku::player::document::PlayerDocument =
            serde_json::from_slice(&crate::support::state::read(&state).unwrap()).unwrap();
        if saved
            .meowfficer
            .and_then(|state| state.home)
            .is_some_and(|home| !home.scene_open)
        {
            true
        } else {
            std::thread::sleep(std::time::Duration::from_millis(20));
            false
        }
    });
    assert!(closed, "connection teardown must close the commander scene");
    common::login(&mut reconnect);
    common::send(
        &mut reconnect,
        25026,
        5,
        &Cs25026 { r#type: 0 }.encode_to_vec(),
    );
    let frame = read_frame(&mut reconnect).unwrap().unwrap();
    assert_eq!(frame.packet_id, 25027);
    drop(reconnect);
    drop(server);
    let saved: shokaku::player::document::PlayerDocument =
        serde_json::from_slice(&crate::support::state::read(&state).unwrap()).unwrap();
    assert!(!saved.meowfficer.unwrap().home.unwrap().scene_open);
    std::fs::remove_file(snapshot).unwrap();
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn cat_home_reconnect_separates_online_and_offline_exp() {
    use shokaku::{
        meowfficer::{home, overview},
        network::router::{Commander, Ctx, FixedClock},
        player::{document::*, gamedata::GameData, state::PlayerState},
    };
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let account = 190001;
    let snapshot = Snapshot::load(std::path::Path::new(&path), Region::Jp, account).unwrap();
    let profile = snapshot.authenticated_profile(account).unwrap();
    let data_dir = common::gamedata_dir();
    std::fs::write(
        data_dir.join("commander_data_template.json"),
        r#"{"10":{"id":10,"rarity":3,"skill_id":0}}"#,
    )
    .unwrap();
    let data = GameData::load(&data_dir).unwrap();
    let state_path = crate::support::temp_dir().join("cat-home-clock.json");
    let persisted = PlayerDocument {
        account_id: account,
        commander_id: profile.commander_id,
        region: "JP".into(),
        guild_membership: Membership::NotJoined,
        meowfficer: Some(MeowfficerState {
            commanders: [(
                1,
                Meowfficer {
                    template_id: 10,
                    level: 1,
                    ..Default::default()
                },
            )]
            .into(),
            home: Some(MeowfficerHome {
                level: 1,
                slots: (1..=8)
                    .map(|id| MeowfficerHomeSlot {
                        id,
                        commander_id: if id == 1 { 1 } else { 0 },
                        exp_time: 100,
                        style: 1,
                        ..Default::default()
                    })
                    .collect(),
                ..Default::default()
            }),
            ..Default::default()
        }),
        ..Default::default()
    };
    crate::support::state::write(&state_path, serde_json::to_vec(&persisted).unwrap()).unwrap();
    let state =
        PlayerState::load(&state_path, Region::Jp, profile, snapshot.owned_ship_ids()).unwrap();
    let opened_at = FixedClock(100);
    let returned_at = FixedClock(220);
    let ctx = Ctx {
        snapshot: Some(&snapshot),
        gamedata: Some(&data),
        player_state: Some(&state),
        clock: &opened_at,
        grant: None,
    };
    home::scene_route(&ctx, Commander(account), Some(Cs25036 { is_open: 0 }));
    home::disconnect_scene(&state, account, Some(&data), 160);
    let ctx = Ctx {
        clock: &returned_at,
        ..ctx
    };
    let response = overview::home_route(&ctx, Commander(account), Cs25026 { r#type: 0 }).unwrap();
    assert_eq!(response.slots[0].cache_exp, 1);
    assert_eq!(
        state.read(Some(account), |doc| doc
            .meowfficer
            .as_ref()
            .unwrap()
            .commanders[&1]
            .exp),
        Some(2)
    );
}
