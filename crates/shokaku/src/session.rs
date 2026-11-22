use std::net::SocketAddr;

pub struct Session {
    pub peer: SocketAddr,
    pub authenticated: Option<u32>,
}

impl Session {
    pub fn new(peer: SocketAddr) -> Self {
        Self {
            peer,
            authenticated: None,
        }
    }
}
