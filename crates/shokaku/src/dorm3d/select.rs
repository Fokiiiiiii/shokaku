use crate::network::router::{Commander, Ctx};
use crate::proto::{Cs28017, Sc28018};

pub struct SelectDorm3dEnter;

impl crate::packet::Packet for SelectDorm3dEnter {
    const REQUEST: u16 = 28_017;
    const RESPONSE: u16 = 28_018;
    type Request = Cs28017;
    type Response = Sc28018;
}

pub fn route(_: &Ctx<'_>, _: Commander, request: Cs28017) -> Option<Sc28018> {
    Some(Sc28018 {
        result: if request.r#type == 0 { 0 } else { 1 },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        network::router::{FixedClock, Router},
        network::session::Session,
        protocol::Frame,
    };
    use prost::Message;

    fn ctx<'a>(clock: &'a FixedClock) -> Ctx<'a> {
        Ctx {
            player_state: None,
            grant: None,
            snapshot: None,
            gamedata: None,
            clock,
        }
    }

    #[test]
    fn route_requires_auth_accepts_ui_type_and_rejects_other_types() {
        let router = Router::new().authed::<SelectDorm3dEnter, _>(route);
        let clock = FixedClock(1);
        let context = ctx(&clock);
        let request = |value| Frame {
            marker: 0,
            packet_id: 28_017,
            packet_index: 77,
            payload: Cs28017 { r#type: value }.encode_to_vec(),
        };
        let unauthenticated = Session::new("127.0.0.1:1".parse().unwrap());
        let failure = router
            .dispatch(&context, &unauthenticated, &request(0))
            .unwrap();
        assert_eq!(
            Sc28018::decode(failure.payload.as_slice()).unwrap().result,
            1
        );

        let authenticated = Session {
            peer: "127.0.0.1:1".parse().unwrap(),
            authenticated: Some(9),
        };
        let success = router
            .dispatch(&context, &authenticated, &request(0))
            .unwrap();
        assert_eq!(success.packet_index, 77);
        assert_eq!(
            Sc28018::decode(success.payload.as_slice()).unwrap().result,
            0
        );
        let rejected = router
            .dispatch(&context, &authenticated, &request(1))
            .unwrap();
        assert_eq!(
            Sc28018::decode(rejected.payload.as_slice()).unwrap().result,
            1
        );
    }
}
