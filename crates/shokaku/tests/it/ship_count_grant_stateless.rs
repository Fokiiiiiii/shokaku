use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    network::router::{Ctx, FixedClock},
    network::session::Session,
    player::gamedata::GameData,
    proto::{Cs11800, Sc11801},
    protocol::Frame,
    ship::grant::{self as ship_grant, GrantConfig},
};
use std::fs;

#[test]
fn stateless_ship_count_uses_granted_roster() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let snapshot = Snapshot::load(path, Region::Jp, 190001).unwrap();
    let dir = crate::support::temp_dir().join(format!("ship-count-grant-{}", std::process::id()));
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
        ("ship_skin_template", r#"{}"#),
        ("ship_level", r#"{"125":{"level":125}}"#),
        ("intimacy_template", r#"{"7":{"upper_bound":20000}}"#),
    ] {
        fs::write(dir.join(format!("{name}.json")), value).unwrap();
    }
    let data = GameData::load(&dir).unwrap();
    let grant = ship_grant::build(&data, &GrantConfig::default()).unwrap();
    assert_eq!(grant.ships.len(), 2);
    assert_ne!(snapshot.owned_ship_ids().len(), grant.ships.len());
    let ctx = Ctx {
        player_state: None,
        snapshot: Some(&snapshot),
        grant: Some(&grant),
        gamedata: Some(&data),
        clock: &FixedClock(0),
    };
    let mut session = Session::new("127.0.0.1:1".parse().unwrap());
    session.authenticated = Some(190001);
    let frame = Frame {
        marker: 0,
        packet_id: 11800,
        packet_index: 42,
        payload: Cs11800 { r#type: 0 }.encode_to_vec(),
    };
    let reply = shokaku::network::routes::router()
        .dispatch(&ctx, &session, &frame)
        .unwrap();
    assert_eq!(
        Sc11801::decode(reply.payload.as_slice())
            .unwrap()
            .ship_count,
        2
    );
    fs::remove_dir_all(dir).unwrap();
}
