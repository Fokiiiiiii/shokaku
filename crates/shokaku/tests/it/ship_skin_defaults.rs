use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    network::router::{Ctx, FixedClock},
    player::gamedata::GameData,
    player::state::PlayerState,
    proto::{Cs12202, Sc12203, TransformInfo},
    ship::grant::{self as ship_grant, GrantConfig},
};

#[test]
fn default_and_remodel_skins_follow_ship_progress() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let dir = crate::support::temp_dir().join(format!("skin-defaults-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for (name, value) in [
        ("gameset", "{}"),
        ("item_data_statistics", "{}"),
        (
            "ship_data_statistics",
            r#"{"10":{"name":"A","nationality":1,"skin_id":70}}"#,
        ),
        (
            "ship_data_template",
            r#"{"10":{"group_type":1,"star":1,"strengthen_id":1,"energy":150}}"#,
        ),
        ("ship_data_group", r#"{"1":{"group_type":1}}"#),
        (
            "ship_data_strengthen",
            r#"{"1":{"durability":[0,0,0,0,0],"level_exp":[0,0,0,0,0]}}"#,
        ),
        ("skill_data_template", "{}"),
        (
            "ship_skin_template",
            r#"{"70":{"ship_group":1,"name":"Default","skin_type":-1},"71":{"ship_group":1,"name":"Retrofit","skin_type":2}}"#,
        ),
        ("ship_data_trans", r#"{"1":{"transform_list":[[[1,101]]]}}"#),
        (
            "transform_data_template",
            r#"{"101":{"max_level":2,"skin_id":71}}"#,
        ),
        ("ship_level", r#"{"125":{"level":125}}"#),
        ("intimacy_template", r#"{"7":{"upper_bound":20000}}"#),
    ] {
        std::fs::write(dir.join(format!("{name}.json")), value).unwrap();
    }
    let data = GameData::load(&dir).unwrap();
    let mut grant = ship_grant::build(
        &data,
        &GrantConfig {
            oath: false,
            id_offset: 3_000_000,
            ..Default::default()
        },
    )
    .unwrap();
    let id = grant.ships[0].id;
    grant.ships[0].transform_list = vec![TransformInfo { id: 101, level: 1 }];
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let state = PlayerState::load(
        &state_path,
        Region::Jp,
        snapshot.authenticated_profile(190001).unwrap(),
        snapshot.owned_ship_ids(),
    )
    .unwrap();
    let clock = FixedClock(1_700_000_000);
    let mut session = shokaku::network::session::Session::new("127.0.0.1:1".parse().unwrap());
    session.authenticated = Some(190001);
    let dispatch = |grant: &shokaku::ship::grant::GrantPlan, skin_id| {
        let ctx = Ctx {
            player_state: Some(&state),
            grant: Some(grant),
            snapshot: Some(&snapshot),
            gamedata: Some(&data),
            clock: &clock,
        };
        let frame = shokaku::protocol::Frame {
            marker: 0,
            packet_id: 12202,
            packet_index: 1,
            payload: Cs12202 {
                ship_id: id,
                skin_id,
                skin_shadow: 0,
            }
            .encode_to_vec(),
        };
        let reply = shokaku::network::routes::router()
            .dispatch(&ctx, &session, &frame)
            .unwrap();
        Sc12203::decode(reply.payload.as_slice()).unwrap().result
    };
    assert_eq!(dispatch(&grant, 70), 0);
    assert_eq!(
        state.read(Some(190001), |doc| doc.saved_skin(id).unwrap().skin_id),
        Some(0)
    );
    assert_eq!(dispatch(&grant, 71), 1);
    grant.ships[0].transform_list[0].level = 2;
    assert_eq!(dispatch(&grant, 71), 0);
    assert_eq!(
        state.read(Some(190001), |doc| doc.saved_skin(id).unwrap().skin_id),
        Some(71)
    );
    std::fs::remove_dir_all(dir).unwrap();
}
