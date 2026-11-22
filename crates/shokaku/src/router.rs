use crate::{
    packet::{Packet, Required},
    player::state::PlayerState,
    protocol::{Frame, reply},
    session::Session,
};
use prost::Message;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Commander(pub u32);

pub trait Clock {
    fn unix_seconds(&self) -> u32;
}

pub struct SystemClock;

impl Clock for SystemClock {
    fn unix_seconds(&self) -> u32 {
        use std::time::{SystemTime, UNIX_EPOCH};
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .ok()
            .and_then(|duration| u32::try_from(duration.as_secs()).ok())
            .unwrap_or(u32::MAX)
    }
}

pub struct FixedClock(pub u32);

impl Clock for FixedClock {
    fn unix_seconds(&self) -> u32 {
        self.0
    }
}

pub struct Ctx<'a> {
    pub player_state: Option<&'a PlayerState>,
    pub snapshot: Option<&'a crate::login::snapshot::Snapshot>,
    pub gamedata: Option<&'a crate::gamedata::GameData>,
    pub clock: &'a dyn Clock,
}

type Handler = Box<dyn Fn(&Ctx<'_>, &Session, &Frame) -> Option<Frame> + Send + Sync>;

pub struct Router {
    handlers: HashMap<u16, Handler>,
}

impl Default for Router {
    fn default() -> Self {
        Self::new()
    }
}

impl Router {
    pub fn new() -> Self {
        Self {
            handlers: HashMap::new(),
        }
    }

    pub fn public<P, F>(mut self, handler: F) -> Self
    where
        P: Packet + 'static,
        P::Request: 'static,
        P::Response: Default + 'static,
        F: Fn(&Ctx<'_>, P::Request) -> Option<P::Response> + Send + Sync + 'static,
    {
        self.handlers.insert(
            P::REQUEST,
            Box::new(move |ctx, _, frame| {
                if frame.marker != 0 || frame.packet_id != P::REQUEST {
                    return None;
                }
                if !crate::wire::has_fields(&frame.payload, <P::Request as Required>::REQUIRED)
                    || !P::valid_payload(&frame.payload)
                {
                    return None;
                }
                let request = P::Request::decode(frame.payload.as_slice()).ok()?;
                let response = handler(ctx, request)?;
                reply(frame, P::RESPONSE, &response)
            }),
        );
        self
    }

    pub fn authed<P, F>(mut self, handler: F) -> Self
    where
        P: Packet + 'static,
        P::Request: 'static,
        P::Response: Default + 'static,
        F: Fn(&Ctx<'_>, Commander, P::Request) -> Option<P::Response> + Send + Sync + 'static,
    {
        self.handlers.insert(
            P::REQUEST,
            Box::new(move |ctx, session, frame| {
                if frame.marker != 0 || frame.packet_id != P::REQUEST {
                    return None;
                }
                if !crate::wire::has_fields(&frame.payload, <P::Request as Required>::REQUIRED)
                    || !P::valid_payload(&frame.payload)
                {
                    return None;
                }
                let commander = Commander(session.authenticated?);
                let request = P::Request::decode(frame.payload.as_slice()).ok()?;
                let response = handler(ctx, commander, request)?;
                reply(frame, P::RESPONSE, &response)
            }),
        );
        self
    }

    pub fn has_handler(&self, packet_id: u16) -> bool {
        self.handlers.contains_key(&packet_id)
    }

    pub fn dispatch(&self, ctx: &Ctx<'_>, session: &Session, frame: &Frame) -> Option<Frame> {
        self.handlers.get(&frame.packet_id)?(ctx, session, frame)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::payload_frame;

    struct TestPacket;

    #[derive(Clone, PartialEq, Message)]
    struct TestRequest {
        #[prost(uint32, optional, tag = "1")]
        value: Option<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    struct TestResponse {
        #[prost(uint32, required, tag = "1")]
        value: u32,
    }

    impl Packet for TestPacket {
        const REQUEST: u16 = 101;
        const RESPONSE: u16 = 102;
        type Request = TestRequest;
        type Response = TestResponse;
    }

    impl Required for TestRequest {
        const REQUIRED: &'static [u32] = &[1];
    }

    fn setup() -> (Router, FixedClock, Session, Frame) {
        let clock = FixedClock(77);
        let router = Router::new().authed::<TestPacket, _>(|ctx, Commander(id), request| {
            Some(TestResponse {
                value: id + request.value? + ctx.clock.unix_seconds(),
            })
        });
        let session = Session {
            peer: "127.0.0.1:1".parse().unwrap(),
            authenticated: Some(5),
        };
        let frame = payload_frame(
            TestPacket::REQUEST,
            0xabc,
            TestRequest { value: Some(2) }.encode_to_vec(),
        );
        (router, clock, session, frame)
    }

    #[test]
    fn dispatches_registered_packets_with_index_and_clock() {
        let (router, clock, session, frame) = setup();
        let ctx = Ctx {
            player_state: None,
            snapshot: None,
            gamedata: None,
            clock: &clock,
        };
        let response = router.dispatch(&ctx, &session, &frame).unwrap();
        assert_eq!(response.packet_id, 102);
        assert_eq!(response.packet_index, 0xabc);
        assert_eq!(
            TestResponse::decode(response.payload.as_slice())
                .unwrap()
                .value,
            84
        );
    }

    #[test]
    fn shared_router_dispatches_on_multiple_threads() {
        let (router, _, _, _) = setup();
        let router = std::sync::Arc::new(router);
        let threads: Vec<_> = (0..4)
            .map(|_| {
                let router = router.clone();
                std::thread::spawn(move || {
                    let (_, clock, session, frame) = setup();
                    let ctx = Ctx {
                        player_state: None,
                        snapshot: None,
                        gamedata: None,
                        clock: &clock,
                    };
                    assert!(router.dispatch(&ctx, &session, &frame).is_some());
                })
            })
            .collect();
        for thread in threads {
            thread.join().unwrap();
        }
    }

    #[test]
    fn unknown_malformed_and_unauthenticated_packets_are_silent() {
        let (router, clock, session, frame) = setup();
        let ctx = Ctx {
            player_state: None,
            snapshot: None,
            gamedata: None,
            clock: &clock,
        };
        let unknown = payload_frame(103, 1, vec![]);
        assert!(!router.has_handler(unknown.packet_id));
        assert!(router.dispatch(&ctx, &session, &unknown).is_none());
        let malformed = payload_frame(TestPacket::REQUEST, 1, vec![0xff]);
        assert!(router.dispatch(&ctx, &session, &malformed).is_none());
        let unauthenticated = Session {
            authenticated: None,
            ..session
        };
        assert!(router.dispatch(&ctx, &unauthenticated, &frame).is_none());
        let missing_required = payload_frame(TestPacket::REQUEST, 1, vec![]);
        assert!(router.dispatch(&ctx, &session, &missing_required).is_none());
    }
}
