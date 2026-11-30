use crate::{
    network::session::Session,
    packet::{Packet, Required},
    player::state::PlayerState,
    protocol::{Frame, reply},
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
    pub grant: Option<&'a crate::ship::grant::GrantPlan>,
    pub snapshot: Option<&'a crate::login::snapshot::Snapshot>,
    pub gamedata: Option<&'a crate::player::gamedata::GameData>,
    pub clock: &'a dyn Clock,
}

pub struct Push {
    pub packet_id: u16,
    pub payload: Vec<u8>,
}

pub struct Reply<R> {
    pub response: R,
    pub pushes: Vec<Push>,
}

impl<R> From<R> for Reply<R> {
    fn from(response: R) -> Self {
        Self {
            response,
            pushes: Vec::new(),
        }
    }
}

impl<R> Reply<R> {
    pub fn with_push<M: Message>(mut self, packet_id: u16, message: &M) -> Self {
        self.pushes.push(Push {
            packet_id,
            payload: message.encode_to_vec(),
        });
        self
    }
}

type HandlerFn = Box<dyn Fn(&Ctx<'_>, &Session, &Frame) -> Option<Vec<Frame>> + Send + Sync>;

struct Handler {
    run: HandlerFn,
    response: u16,
    has_result: bool,
    failure_payload: Option<Vec<u8>>,
}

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

    pub fn public<P, F>(self, handler: F) -> Self
    where
        P: Packet + 'static,
        P::Request: 'static,
        P::Response: Default + 'static,
        F: Fn(&Ctx<'_>, P::Request) -> Option<P::Response> + Send + Sync + 'static,
    {
        self.public_with_pushes::<P, _>(move |ctx, req| handler(ctx, req).map(Reply::from))
    }

    pub fn authed<P, F>(self, handler: F) -> Self
    where
        P: Packet + 'static,
        P::Request: 'static,
        P::Response: Default + 'static,
        F: Fn(&Ctx<'_>, Commander, P::Request) -> Option<P::Response> + Send + Sync + 'static,
    {
        self.authed_with_pushes::<P, _>(move |ctx, commander, req| {
            handler(ctx, commander, req).map(Reply::from)
        })
    }

    pub fn public_with_pushes<P, F>(mut self, handler: F) -> Self
    where
        P: Packet + 'static,
        P::Request: 'static,
        P::Response: Default + 'static,
        F: Fn(&Ctx<'_>, P::Request) -> Option<Reply<P::Response>> + Send + Sync + 'static,
    {
        assert!(
            !self.handlers.contains_key(&P::REQUEST),
            "duplicate request ID {}",
            P::REQUEST
        );
        self.register::<P>(Box::new(move |ctx, _, frame| {
            if frame.marker != 0
                || frame.packet_id != P::REQUEST
                || !crate::wire::has_fields(&frame.payload, <P::Request as Required>::REQUIRED)
                || !P::valid_payload(&frame.payload)
            {
                return None;
            }
            let request = P::Request::decode(frame.payload.as_slice()).ok()?;
            frames(frame, P::RESPONSE, handler(ctx, request)?)
        }));
        self
    }

    pub fn authed_with_pushes<P, F>(mut self, handler: F) -> Self
    where
        P: Packet + 'static,
        P::Request: 'static,
        P::Response: Default + 'static,
        F: Fn(&Ctx<'_>, Commander, P::Request) -> Option<Reply<P::Response>>
            + Send
            + Sync
            + 'static,
    {
        assert!(
            !self.handlers.contains_key(&P::REQUEST),
            "duplicate request ID {}",
            P::REQUEST
        );
        self.register::<P>(Box::new(move |ctx, session, frame| {
            if frame.marker != 0
                || frame.packet_id != P::REQUEST
                || !crate::wire::has_fields(&frame.payload, <P::Request as Required>::REQUIRED)
                || !P::valid_payload(&frame.payload)
            {
                return None;
            }
            let commander = Commander(session.authenticated?);
            let request = P::Request::decode(frame.payload.as_slice()).ok()?;
            frames(frame, P::RESPONSE, handler(ctx, commander, request)?)
        }));
        self
    }

    pub fn authed_many<P, F>(self, handler: F) -> Self
    where
        P: Packet + 'static,
        P::Request: 'static,
        P::Response: Default + 'static,
        F: Fn(&Ctx<'_>, Commander, P::Request) -> Option<Vec<P::Response>> + Send + Sync + 'static,
    {
        self.authed_many_with_pushes::<P, _>(move |ctx, commander, request| {
            Some(
                handler(ctx, commander, request)?
                    .into_iter()
                    .map(Reply::from)
                    .collect(),
            )
        })
    }

    pub fn authed_many_with_pushes<P, F>(mut self, handler: F) -> Self
    where
        P: Packet + 'static,
        P::Request: 'static,
        P::Response: Default + 'static,
        F: Fn(&Ctx<'_>, Commander, P::Request) -> Option<Vec<Reply<P::Response>>>
            + Send
            + Sync
            + 'static,
    {
        assert!(
            !self.handlers.contains_key(&P::REQUEST),
            "duplicate request ID {}",
            P::REQUEST
        );
        self.register::<P>(Box::new(move |ctx, session, frame| {
            if frame.marker != 0
                || frame.packet_id != P::REQUEST
                || !crate::wire::has_fields(&frame.payload, <P::Request as Required>::REQUIRED)
                || !P::valid_payload(&frame.payload)
            {
                return None;
            }
            let commander = Commander(session.authenticated?);
            let request = P::Request::decode(frame.payload.as_slice()).ok()?;
            let mut output = Vec::new();
            for response in handler(ctx, commander, request)? {
                output.extend(frames(frame, P::RESPONSE, response)?);
            }
            Some(output)
        }));
        self
    }

    pub fn authed_push<P, F>(mut self, handler: F) -> Self
    where
        P: Packet + 'static,
        P::Request: 'static,
        P::Response: 'static,
        F: Fn(&Ctx<'_>, Commander, P::Request) -> Option<P::Response> + Send + Sync + 'static,
    {
        assert!(
            !self.handlers.contains_key(&P::REQUEST),
            "duplicate request ID {}",
            P::REQUEST
        );
        self.register::<P>(Box::new(move |ctx, session, frame| {
            if frame.marker != 0
                || frame.packet_id != P::REQUEST
                || !crate::wire::has_fields(&frame.payload, <P::Request as Required>::REQUIRED)
                || !P::valid_payload(&frame.payload)
            {
                return None;
            }
            let commander = Commander(session.authenticated?);
            let request = P::Request::decode(frame.payload.as_slice()).ok()?;
            let response = handler(ctx, commander, request)?;
            let payload = response.encode_to_vec();
            crate::protocol::encode_frame(P::RESPONSE, 0, &payload)?;
            Some(vec![Frame {
                marker: 0,
                packet_id: P::RESPONSE,
                packet_index: 0,
                payload,
            }])
        }));
        self
    }

    pub fn authed_silent<P, F>(mut self, handler: F) -> Self
    where
        P: Packet + 'static,
        P::Request: 'static,
        F: Fn(&Ctx<'_>, Commander, Option<P::Request>) + Send + Sync + 'static,
    {
        assert!(
            !self.handlers.contains_key(&P::REQUEST),
            "duplicate request ID {}",
            P::REQUEST
        );
        self.register::<P>(Box::new(move |ctx, session, frame| {
            if frame.marker != 0 || frame.packet_id != P::REQUEST {
                return None;
            }
            let commander = Commander(session.authenticated?);
            let request =
                if crate::wire::has_fields(&frame.payload, <P::Request as Required>::REQUIRED)
                    && P::valid_payload(&frame.payload)
                {
                    P::Request::decode(frame.payload.as_slice()).ok()
                } else {
                    None
                };
            handler(ctx, commander, request);
            Some(Vec::new())
        }));
        self
    }

    pub fn authed_silent_with_pushes<P, F>(mut self, handler: F) -> Self
    where
        P: Packet + 'static,
        P::Request: 'static,
        P::Response: Default + 'static,
        F: Fn(&Ctx<'_>, Commander, P::Request) -> Option<Reply<P::Response>>
            + Send
            + Sync
            + 'static,
    {
        assert!(
            !self.handlers.contains_key(&P::REQUEST),
            "duplicate request ID {}",
            P::REQUEST
        );
        self.register::<P>(Box::new(move |ctx, session, frame| {
            if frame.marker != 0
                || frame.packet_id != P::REQUEST
                || !crate::wire::has_fields(&frame.payload, <P::Request as Required>::REQUIRED)
                || !P::valid_payload(&frame.payload)
            {
                return None;
            }
            let commander = Commander(session.authenticated?);
            let request = P::Request::decode(frame.payload.as_slice()).ok()?;
            let result = handler(ctx, commander, request)?;
            result
                .pushes
                .into_iter()
                .map(|push| {
                    crate::protocol::encode_frame(push.packet_id, 0, &push.payload)?;
                    Some(Frame {
                        marker: 0,
                        packet_id: push.packet_id,
                        packet_index: 0,
                        payload: push.payload,
                    })
                })
                .collect()
        }));
        self
    }

    fn register<P: Packet>(&mut self, run: HandlerFn) {
        let name = std::any::type_name::<P::Response>()
            .rsplit("::")
            .next()
            .unwrap_or("");
        let source = include_str!("../../../shokaku-core/src/proto/mod.rs");
        self.handlers.insert(
            P::REQUEST,
            Handler {
                run,
                response: P::RESPONSE,
                has_result: response_has_result(source, name),
                failure_payload: P::failure_response().map(|message| message.encode_to_vec()),
            },
        );
    }

    pub fn has_handler(&self, packet_id: u16) -> bool {
        self.handlers.contains_key(&packet_id)
    }

    pub fn dispatch(&self, ctx: &Ctx<'_>, session: &Session, frame: &Frame) -> Option<Frame> {
        self.dispatch_all(ctx, session, frame)?.into_iter().next()
    }
    pub fn dispatch_all(
        &self,
        ctx: &Ctx<'_>,
        session: &Session,
        frame: &Frame,
    ) -> Option<Vec<Frame>> {
        let handler = self.handlers.get(&frame.packet_id)?;
        let normalized;
        let frame = if frame.packet_id == 15008 && frame.payload == [1] {
            normalized = Frame {
                marker: frame.marker,
                packet_id: frame.packet_id,
                packet_index: frame.packet_index,
                payload: Vec::new(),
            };
            &normalized
        } else {
            frame
        };
        (handler.run)(ctx, session, frame).or_else(|| {
            (handler.response != 0).then(|| {
                vec![Frame {
                    marker: 0,
                    packet_id: handler.response,
                    packet_index: frame.packet_index,
                    payload: if let Some(payload) = &handler.failure_payload {
                        payload.clone()
                    } else if handler.has_result {
                        vec![8, 1]
                    } else {
                        Vec::new()
                    },
                }]
            })
        })
    }
}

fn response_has_result(source: &str, name: &str) -> bool {
    let declaration = format!("pub struct {name} {{");
    let Some((_, body)) = source.split_once(&declaration) else {
        return false;
    };
    let lines = body.lines().take_while(|line| *line != "}");
    lines.clone().zip(lines.skip(1)).any(|(attribute, field)| {
        attribute.contains("tag = \"1\"") && field.trim_start().starts_with("pub result:")
    })
}

fn frames<R: Message>(request: &Frame, id: u16, result: Reply<R>) -> Option<Vec<Frame>> {
    let mut frames = vec![reply(request, id, &result.response)?];
    for push in result.pushes {
        crate::protocol::encode_frame(push.packet_id, 0, &push.payload)?;
        frames.push(Frame {
            marker: 0,
            packet_id: push.packet_id,
            packet_index: 0,
            payload: push.payload,
        });
    }
    Some(frames)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::network::testkit::payload_frame;

    #[test]
    fn response_result_detection_accepts_lf_and_crlf() {
        for newline in ["\n", "\r\n"] {
            let source = [
                "pub struct NoResult {",
                "    #[prost(uint32, required, tag = \"1\")]",
                "    pub value: u32,",
                "}",
                "pub struct ResultWithDifferentTag {",
                "    #[prost(uint32, required, tag = \"2\")]",
                "    pub result: u32,",
                "}",
                "pub struct WithResult {",
                "    #[prost(uint32, required, tag = \"1\")]",
                "    pub result: u32,",
                "}",
            ]
            .join(newline);
            assert!(response_has_result(&source, "WithResult"));
            assert!(!response_has_result(&source, "NoResult"));
            assert!(!response_has_result(&source, "ResultWithDifferentTag"));
        }
    }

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
    #[should_panic(expected = "duplicate request ID 101")]
    fn duplicate_registration_panics() {
        let _ = Router::new()
            .public::<TestPacket, _>(|_, _| None)
            .authed::<TestPacket, _>(|_, _, _| None);
    }

    #[test]
    fn dispatches_registered_packets_with_index_and_clock() {
        let (router, clock, session, frame) = setup();
        let ctx = Ctx {
            grant: None,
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
    fn pushes_follow_response_and_silence_stays_silent() {
        let (_, clock, session, frame) = setup();
        let ctx = Ctx {
            grant: None,
            player_state: None,
            snapshot: None,
            gamedata: None,
            clock: &clock,
        };
        let router = Router::new().authed_with_pushes::<TestPacket, _>(|_, _, req| {
            (req.value? != 0).then(|| {
                Reply::from(TestResponse { value: 3 }).with_push(103, &TestResponse { value: 4 })
            })
        });
        let result = router.dispatch_all(&ctx, &session, &frame).unwrap();
        assert_eq!(
            result
                .iter()
                .map(|f| (f.packet_id, f.packet_index))
                .collect::<Vec<_>>(),
            vec![(102, 0xabc), (103, 0)]
        );
        let zero = payload_frame(101, 1, TestRequest { value: Some(0) }.encode_to_vec());
        assert_eq!(
            router.dispatch_all(&ctx, &session, &zero).unwrap()[0].payload,
            Vec::<u8>::new()
        );
        let single = Router::new().public::<TestPacket, _>(|_, _| Some(TestResponse { value: 1 }));
        assert_eq!(
            single.dispatch_all(&ctx, &session, &frame).unwrap().len(),
            1
        );
    }

    #[test]
    fn detects_result_fields_in_lf_and_crlf_protocol_sources() {
        let source = concat!(
            "pub struct ErrorReply {\n",
            "    #[prost(uint32, required, tag = \"1\")]\n",
            "    pub result: u32,\n",
            "}\n",
            "pub struct DataReply {\n",
            "    #[prost(uint32, required, tag = \"1\")]\n",
            "    pub value: u32,\n",
            "    #[prost(uint32, required, tag = \"2\")]\n",
            "    pub result: u32,\n",
            "}\n",
        );
        for source in [source.to_owned(), source.replace('\n', "\r\n")] {
            assert!(response_has_result(&source, "ErrorReply"));
            assert!(!response_has_result(&source, "DataReply"));
        }
    }

    #[test]
    fn empty_sell_sentinel_and_failure_fallback() {
        let (_, clock, session, _) = setup();
        let ctx = Ctx {
            grant: None,
            player_state: None,
            snapshot: None,
            gamedata: None,
            clock: &clock,
        };
        let router = crate::network::routes::router();
        for payload in [vec![1], vec![]] {
            let response = router
                .dispatch(&ctx, &session, &payload_frame(15008, 104, payload))
                .unwrap();
            assert_eq!(
                (response.packet_id, response.packet_index, response.payload),
                (15009, 104, vec![8, 0])
            );
        }
        let response = router
            .dispatch(&ctx, &session, &payload_frame(15008, 105, vec![0xff]))
            .unwrap();
        assert_eq!(
            (response.packet_id, response.packet_index, response.payload),
            (15009, 105, vec![8, 1])
        );
        let response = router
            .dispatch(&ctx, &session, &payload_frame(12406, 106, vec![0xff]))
            .unwrap();
        assert_eq!(
            (response.packet_id, response.packet_index, response.payload),
            (12407, 106, vec![])
        );
        assert!(
            router
                .dispatch(&ctx, &session, &payload_frame(12299, 0, vec![0xff]))
                .is_none()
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
                        grant: None,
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
            grant: None,
            player_state: None,
            snapshot: None,
            gamedata: None,
            clock: &clock,
        };
        let unknown = payload_frame(103, 1, vec![]);
        assert!(!router.has_handler(unknown.packet_id));
        assert!(router.dispatch(&ctx, &session, &unknown).is_none());
        let malformed = payload_frame(TestPacket::REQUEST, 1, vec![0xff]);
        assert!(router.dispatch(&ctx, &session, &malformed).is_some());
        let unauthenticated = Session {
            authenticated: None,
            ..session
        };
        assert!(router.dispatch(&ctx, &unauthenticated, &frame).is_some());
        let missing_required = payload_frame(TestPacket::REQUEST, 1, vec![]);
        assert!(router.dispatch(&ctx, &session, &missing_required).is_some());
    }
}

#[cfg(test)]
mod route_audit {
    #[test]
    fn construct_router() {
        let router = crate::network::routes::router();
        for id in [
            18003, 18001, 18006, 18104, 60037, 12102, 12104, 10996, 10800, 11001, 10026, 10018,
            10020, 10022, 10802, 10100,
        ] {
            assert!(
                !router.has_handler(id),
                "legacy request ID {id} is registered twice"
            );
        }
    }
}
