pub mod projection;
pub mod roster;
pub mod snapshot;
mod wire;

use crate::protocol::{Frame, encode_frame};
use argon2::{Argon2, PasswordHash, PasswordVerifier};
use prost::Message;
use std::net::{IpAddr, SocketAddr};
use std::num::NonZeroU32;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use subtle::ConstantTimeEq;
use wire::{
    JoinRequest, JoinResponse, ListRequest, ListResponse, LoginRequest, LoginResponse, Server,
};

const SERVER_ID: u32 = 1;
const LOCAL_LOGIN: u32 = 2;
const LOGIN_UNAVAILABLE: u32 = 11;
const INVALID_ACCOUNT: u32 = 1_010;
const INVALID_PASSWORD: u32 = 1_020;

#[derive(Clone, Copy)]
pub enum Region {
    Jp,
    En,
    Cn,
    Kr,
    Tw,
}

impl Region {
    pub fn parse(code: &str) -> Option<Self> {
        match code.to_ascii_uppercase().as_str() {
            "JP" => Some(Self::Jp),
            "EN" => Some(Self::En),
            "CN" => Some(Self::Cn),
            "KR" => Some(Self::Kr),
            "TW" => Some(Self::Tw),
            _ => None,
        }
    }

    fn code(self) -> &'static str {
        match self {
            Self::Jp => "JP",
            Self::En => "EN",
            Self::Cn => "CN",
            Self::Kr => "KR",
            Self::Tw => "TW",
        }
    }
}

pub struct LocalAccount {
    name: String,
    password_hash: String,
    id: NonZeroU32,
}

impl LocalAccount {
    pub fn id(&self) -> u32 {
        self.id.get()
    }

    pub fn new(name: String, password_hash: String, id: NonZeroU32) -> Option<Self> {
        let hash = PasswordHash::new(&password_hash).ok()?;
        (hash.algorithm.as_str() == "argon2id"
            && hash.hash.is_some()
            && hash.salt.is_some()
            && !name.trim().is_empty()
            && name.len() <= 128)
            .then_some(Self {
                name,
                password_hash,
                id,
            })
    }
}

struct Ticket {
    value: String,
    ip: IpAddr,
    expires: Instant,
}

pub struct Lobby {
    server: Option<Server>,
    account: Option<LocalAccount>,
    ticket: Mutex<Option<Ticket>>,
}

impl Lobby {
    pub fn new(region: Region, address: SocketAddr, account: Option<LocalAccount>) -> Option<Self> {
        if account.is_some() && !address.ip().is_loopback() {
            return None;
        }
        Some(Self {
            server: (!address.ip().is_unspecified()).then(|| Server {
                ids: vec![SERVER_ID],
                name: format!("翔鶴 {}", region.code()),
                ip: address.ip().to_string(),
                port: u32::from(address.port()),
                state: 0,
            }),
            account,
            ticket: Mutex::new(None),
        })
    }

    pub fn dispatch(
        &self,
        peer: SocketAddr,
        frame: &Frame,
        authenticated: &mut Option<u32>,
    ) -> Option<Vec<u8>> {
        if frame.marker != 0 {
            return None;
        }
        let (id, body) = match frame.packet_id {
            10_018 => {
                ListRequest::decode(frame.payload.as_slice()).ok()?.arg?;
                (
                    10_019,
                    ListResponse {
                        servers: self.servers(),
                    }
                    .encode_to_vec(),
                )
            }
            10_020 if frame.payload.len() <= 2048 => {
                let request = LoginRequest::decode(frame.payload.as_slice()).ok()?;
                let mut response = LoginResponse {
                    result: INVALID_ACCOUNT,
                    servers: self.servers(),
                    account_id: 0,
                    ticket: String::new(),
                    device: Some(0),
                };
                if request.login_type == Some(LOCAL_LOGIN) && request.check_key.is_some() {
                    match self.login(peer.ip(), request) {
                        Ok((id, ticket)) => {
                            response.result = 0;
                            response.account_id = id;
                            response.ticket = ticket;
                        }
                        Err(result) => response.result = result,
                    }
                }
                (10_021, response.encode_to_vec())
            }
            10_022 if frame.payload.len() <= 2048 => {
                let request = JoinRequest::decode(frame.payload.as_slice()).ok()?;
                let id = self.join(peer.ip(), request)?;
                *authenticated = Some(id);
                (
                    10_023,
                    JoinResponse {
                        result: 0,
                        user_id: id,
                        ticket: String::new(),
                    }
                    .encode_to_vec(),
                )
            }
            _ => return None,
        };
        encode_frame(id, frame.packet_index, &body)
    }

    fn servers(&self) -> Vec<Server> {
        self.server.iter().cloned().collect()
    }

    fn login(&self, ip: IpAddr, request: LoginRequest) -> Result<(u32, String), u32> {
        let account = self.account.as_ref().ok_or(INVALID_ACCOUNT)?;
        let name = request.account.as_deref().ok_or(INVALID_ACCOUNT)?.trim();
        if !ip.is_loopback() || name != account.name.trim() {
            return Err(INVALID_ACCOUNT);
        }
        let password = request
            .password
            .as_deref()
            .filter(|value| !value.is_empty() && value.len() <= 256)
            .ok_or(INVALID_PASSWORD)?;
        let mut pending = self.ticket.try_lock().map_err(|_| LOGIN_UNAVAILABLE)?;
        let hash = PasswordHash::new(&account.password_hash).map_err(|_| LOGIN_UNAVAILABLE)?;
        Argon2::default()
            .verify_password(password.as_bytes(), &hash)
            .map_err(|_| INVALID_PASSWORD)?;

        let mut entropy = [0; 16];
        getrandom::fill(&mut entropy).map_err(|_| LOGIN_UNAVAILABLE)?;
        let value = format!("{:032x}", u128::from_be_bytes(entropy));
        *pending = Some(Ticket {
            value: value.clone(),
            ip,
            expires: Instant::now() + Duration::from_secs(120),
        });
        Ok((account.id.get(), value))
    }

    fn join(&self, ip: IpAddr, request: JoinRequest) -> Option<u32> {
        let id = self.account.as_ref()?.id.get();
        let ticket = request.ticket.as_deref()?;
        if request.account_id != Some(id)
            || request.server_id != Some(SERVER_ID)
            || request.platform.is_none()
            || request.check_key.is_none()
            || request.device_id.is_none()
        {
            return None;
        }
        let mut pending = self.ticket.try_lock().ok()?;
        let issued = pending.as_ref()?;
        if issued.ip != ip
            || issued.expires <= Instant::now()
            || !bool::from(issued.value.as_bytes().ct_eq(ticket.as_bytes()))
        {
            return None;
        }
        pending.take();
        Some(id)
    }
}

#[cfg(test)]
mod tests;
