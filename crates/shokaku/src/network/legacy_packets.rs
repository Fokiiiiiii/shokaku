use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{Cs64990, Sc64991, TempTest, Testtt},
};

pub struct ProtocolTest;
impl Packet for ProtocolTest {
    const REQUEST: u16 = 64990;
    const RESPONSE: u16 = 64991;
    type Request = Cs64990;
    type Response = Sc64991;
}

pub fn protocol_test(_ctx: &Ctx<'_>, _commander: Commander, req: Cs64990) -> Option<Sc64991> {
    Some(Sc64991 {
        test: TempTest {
            message_test: Some(Testtt { test: req.test }),
            int_test: Some(req.test),
        },
        test2: None,
    })
}
