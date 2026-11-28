use shokaku::{
    dorm3d::settings::record_visit,
    network::router::{Commander, Ctx, FixedClock},
    proto::Cs28036,
};

#[test]
fn visit_returns_failure_when_store_is_unavailable() {
    let clock = FixedClock(123);
    let ctx = Ctx {
        player_state: None,
        grant: None,
        snapshot: None,
        gamedata: None,
        clock: &clock,
    };
    assert_eq!(
        record_visit(&ctx, Commander(1), Cs28036 { ship_id: 20220 })
            .unwrap()
            .response
            .result,
        1
    );
}
