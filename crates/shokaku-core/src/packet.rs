pub trait Required {
    const REQUIRED: &'static [u32];
}

pub trait Packet {
    const REQUEST: u16;
    const RESPONSE: u16;
    type Request: prost::Message + Default + Required;
    type Response: prost::Message;
    fn failure_response() -> Option<Self::Response> {
        None
    }
    fn valid_payload(_payload: &[u8]) -> bool {
        true
    }
}
