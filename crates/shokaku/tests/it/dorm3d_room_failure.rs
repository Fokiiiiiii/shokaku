use shokaku::{
    dorm3d::room_and_favor_progress as dorm3d_actions,
    network::router::{Commander, Ctx, FixedClock},
    proto::Cs28001,
};

#[test]
fn room_unlock_returns_failure_when_player_state_is_unavailable() {
    let clock = FixedClock(100);
    let context = Ctx {
        player_state: None,
        grant: None,
        snapshot: None,
        gamedata: None,
        clock: &clock,
    };
    let response = dorm3d_actions::room_unlock(&context, Commander(1), Cs28001 { room_id: 1 })
        .expect("request receives a response");
    assert_eq!(response.response.result, 1);
}
