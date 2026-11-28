use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    network::router::{Ctx, FixedClock},
    network::session::Session,
    proto::{Cs11800, Sc11801},
    protocol::Frame,
};

#[test]
fn stateless_ship_count_matches_login_snapshot() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let snapshot = Snapshot::load(path, Region::Jp, 190001).unwrap();
    let ctx = Ctx {
        player_state: None,
        snapshot: Some(&snapshot),
        grant: None,
        gamedata: None,
        clock: &FixedClock(0),
    };
    let mut session = Session::new("127.0.0.1:1".parse().unwrap());
    let frame = Frame {
        marker: 0,
        packet_id: 11800,
        packet_index: 42,
        payload: Cs11800 { r#type: 0 }.encode_to_vec(),
    };
    let router = shokaku::network::routes::router();
    assert_eq!(
        router.dispatch(&ctx, &session, &frame).unwrap().payload,
        Vec::<u8>::new()
    );
    session.authenticated = Some(190002);
    assert_eq!(
        router.dispatch(&ctx, &session, &frame).unwrap().payload,
        Vec::<u8>::new()
    );
    session.authenticated = Some(190001);
    let response = router.dispatch(&ctx, &session, &frame).unwrap();
    assert_eq!(response.packet_index, 42);
    assert_eq!(
        Sc11801::decode(response.payload.as_slice())
            .unwrap()
            .ship_count as usize,
        snapshot.owned_ship_ids().len()
    );
}
