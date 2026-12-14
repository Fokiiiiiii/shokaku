use prost::Message;
use shokaku::{
    login::{Region, roster::Roster, snapshot::Snapshot},
    network::router::{Commander, Ctx, FixedClock},
    network::session::Session,
    player::gamedata::GameData,
    player::{
        document::{PlayerDocument, ShipProgress, ShipSkin},
        state::PlayerState,
    },
    proto::{Cs11800, Cs12034, Cs12202, Sc11801, Sc12203},
    protocol::Frame,
    ship::grant::{self as ship_grant, GrantConfig},
    ship::rename as ship_rename,
};
use std::{collections::BTreeSet, fs};

#[test]
fn grant_roster_and_routes() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let snapshot = Snapshot::load(path, Region::Jp, 190001).unwrap();
    let dir = crate::support::temp_dir().join(format!("roster-grant-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    for (name, value) in [
        ("gameset", r#"{}"#),
        ("item_data_statistics", r#"{}"#),
        (
            "ship_data_statistics",
            r#"{"10":{"name":"A","nationality":1},"20":{"name":"B","nationality":1}}"#,
        ),
        (
            "ship_data_template",
            r#"{"10":{"group_type":1,"star":1,"strengthen_id":1,"energy":150},"20":{"group_type":2,"star":1,"strengthen_id":1,"energy":150}}"#,
        ),
        (
            "ship_data_group",
            r#"{"1":{"group_type":1},"2":{"group_type":2}}"#,
        ),
        (
            "ship_data_strengthen",
            r#"{"1":{"durability":[0,0,0,0,0],"level_exp":[0,0,0,0,0]}}"#,
        ),
        ("skill_data_template", r#"{}"#),
        (
            "ship_skin_template",
            r#"{"21":{"name":"skin","ship_group":1,"skin_type":0},"22":{"name":"excluded","ship_group":1,"skin_type":0}}"#,
        ),
        ("ship_level", r#"{"125":{"level":125}}"#),
        ("intimacy_template", r#"{"7":{"upper_bound":20000}}"#),
    ] {
        fs::write(dir.join(format!("{name}.json")), value).unwrap();
    }
    let data = GameData::load(&dir).unwrap();
    let mut config = GrantConfig {
        id_offset: 3_000_000,
        ..Default::default()
    };
    config.skins.exclude_ids.push(22);
    let grant = ship_grant::build(&data, &config).unwrap();
    let ids = BTreeSet::from([3_000_001, 3_000_002]);
    assert!(ids.is_disjoint(snapshot.owned_ship_ids()));
    let mut doc = PlayerDocument::default();
    doc.ship_locks.insert(3_000_001, true);
    doc.ship_preferences.insert(3_000_001, 1);
    doc.ship_names.insert(
        3_000_001,
        ShipProgress {
            name: "new".into(),
            rename_time: 10,
        },
    );
    doc.ship_skins.insert(
        3_000_001,
        ShipSkin {
            skin_id: 21,
            skin_shadow: 0,
        },
    );
    let roster = Roster::new(&snapshot, Some(&grant), &doc);
    assert_eq!(roster.owned_ids(), &ids);
    assert_eq!(
        roster.ships().map(|s| s.id).collect::<Vec<_>>(),
        vec![3_000_001, 3_000_002]
    );
    assert_eq!(roster.owned_skin_ids(0).unwrap(), BTreeSet::from([21]));
    let ship = roster.ship(3_000_001).unwrap();
    assert_eq!(
        (ship.template_id, ship.proposed, ship.rename_time),
        (10, true, 10)
    );
    assert_eq!(
        (
            ship.name.as_deref(),
            ship.effective_locked,
            ship.effective_preference,
            ship.current_skin_id
        ),
        (Some("new"), true, 1, 21)
    );
    let baseline_doc = PlayerDocument::default();
    let baseline = Roster::new(&snapshot, None, &baseline_doc);
    assert_eq!(baseline.owned_ids(), snapshot.owned_ship_ids());
    assert_eq!(baseline.ships().count(), snapshot.owned_ship_ids().len());
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let state_path = dir.join("state.json");
    let state_doc = PlayerDocument {
        region: "JP".into(),
        account_id: profile.account_id,
        commander_id: profile.commander_id,
        ..Default::default()
    };
    crate::support::state::write(&state_path, serde_json::to_vec(&state_doc).unwrap()).unwrap();
    let state = PlayerState::load(&state_path, Region::Jp, profile, &ids).unwrap();
    let clock = FixedClock(3_000_000);
    let ctx = Ctx {
        player_state: Some(&state),
        snapshot: Some(&snapshot),
        grant: Some(&grant),
        gamedata: Some(&data),
        clock: &clock,
    };
    let commander = Commander(190001);
    let rename = || Cs12034 {
        ship_id: 3_000_001,
        name: "name".into(),
    };
    assert_eq!(
        ship_rename::route(&ctx, commander, rename())
            .unwrap()
            .result,
        0
    );
    assert_eq!(
        ship_rename::route(&ctx, commander, rename())
            .unwrap()
            .result,
        4
    );
    let session = Session {
        peer: "127.0.0.1:1".parse().unwrap(),
        authenticated: Some(190001),
    };
    let router = shokaku::network::routes::router();
    let dispatch = |packet_id, payload| {
        router
            .dispatch(
                &ctx,
                &session,
                &Frame {
                    marker: 0,
                    packet_id,
                    packet_index: 1,
                    payload,
                },
            )
            .unwrap()
            .payload
    };
    for (skin_id, expected) in [(21, 0), (22, 1)] {
        let bytes = dispatch(
            12202,
            Cs12202 {
                ship_id: 3_000_001,
                skin_id,
                skin_shadow: 0,
            }
            .encode_to_vec(),
        );
        assert_eq!(Sc12203::decode(bytes.as_slice()).unwrap().result, expected);
    }
    let bytes = dispatch(11800, Cs11800 { r#type: 0 }.encode_to_vec());
    assert_eq!(Sc11801::decode(bytes.as_slice()).unwrap().ship_count, 2);
    drop(state);
    fs::remove_dir_all(dir).unwrap();
}
