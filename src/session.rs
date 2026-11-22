use std::net::SocketAddr;

pub(crate) struct Session {
    pub(crate) peer: SocketAddr,
    pub(crate) authenticated: Option<u32>,
}

impl Session {
    pub(crate) fn new(peer: SocketAddr) -> Self {
        Self {
            peer,
            authenticated: None,
        }
    }
}
