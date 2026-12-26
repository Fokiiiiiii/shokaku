pub mod clock_rows;
mod current;
pub mod field_order;
pub mod gallery;
pub mod new_account;
pub mod profile_rows;
pub mod profile_stats;
pub mod projection;
pub mod roster;
pub mod snapshot;
pub mod tables;
pub mod wire_form;

pub(crate) fn monday_reference(region: Region) -> u32 {
    match region {
        Region::Jp | Region::Kr => 1_606_057_200,
        Region::Cn | Region::Tw => 1_606_060_800,
        Region::En => 1_606_114_800,
    }
}

mod wire;

use crate::player::{state::PlayerState, store::StoreError};
use crate::protocol::{Frame, encode_frame};
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier, password_hash::SaltString};
use prost::Message;
use std::net::{IpAddr, SocketAddr};
use std::num::NonZeroU32;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use subtle::ConstantTimeEq;
use wire::{
    JoinRequest, JoinResponse, ListRequest, ListResponse, LoginRequest, LoginResponse,
    RegisterRequest, RegisterResponse, Server,
};

const SERVER_ID: u32 = 1;
const LOCAL_LOGIN: u32 = 2;
const SDK_LOGIN: u32 = 1;
const LOGIN_UNAVAILABLE: u32 = 11;
const INVALID_ACCOUNT: u32 = 1_010;
const INVALID_PASSWORD: u32 = 1_020;
const SDK_LOGIN_SUFFIX: &str = "dettimrepsignihtyrevednaeurtsignihton";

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

    pub(crate) fn code(self) -> &'static str {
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

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct LocalRegistration {
    name: String,
    password_hash: String,
}

pub struct SdkAccount {
    channel: String,
    uid: String,
    id: NonZeroU32,
    trust_uid: bool,
}

impl SdkAccount {
    pub fn new(channel: String, uid: String, id: NonZeroU32) -> Option<Self> {
        (valid_channel(&channel) && valid_uid(&uid)).then_some(Self {
            channel,
            uid,
            id,
            trust_uid: false,
        })
    }

    pub fn with_trusted_uid(mut self) -> Self {
        self.trust_uid = true;
        self
    }

    pub fn id(&self) -> u32 {
        self.id.get()
    }

    pub fn channel(&self) -> &str {
        &self.channel
    }
}

fn valid_channel(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

fn valid_uid(value: &str) -> bool {
    !value.is_empty() && value.len() <= 20 && value.bytes().all(|byte| byte.is_ascii_digit())
}

fn uid_bytes(value: &str) -> [u8; 20] {
    let mut bytes = [0; 20];
    for (index, byte) in value.bytes().take(20).enumerate() {
        bytes[index] = byte;
    }
    bytes
}

fn md5_hex(input: &[u8]) -> String {
    const SHIFT: [u32; 64] = [
        7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 5, 9, 14, 20, 5, 9, 14, 20, 5,
        9, 14, 20, 5, 9, 14, 20, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 6, 10,
        15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
    ];
    const TABLE: [u32; 64] = [
        0xd76aa478, 0xe8c7b756, 0x242070db, 0xc1bdceee, 0xf57c0faf, 0x4787c62a, 0xa8304613,
        0xfd469501, 0x698098d8, 0x8b44f7af, 0xffff5bb1, 0x895cd7be, 0x6b901122, 0xfd987193,
        0xa679438e, 0x49b40821, 0xf61e2562, 0xc040b340, 0x265e5a51, 0xe9b6c7aa, 0xd62f105d,
        0x02441453, 0xd8a1e681, 0xe7d3fbc8, 0x21e1cde6, 0xc33707d6, 0xf4d50d87, 0x455a14ed,
        0xa9e3e905, 0xfcefa3f8, 0x676f02d9, 0x8d2a4c8a, 0xfffa3942, 0x8771f681, 0x6d9d6122,
        0xfde5380c, 0xa4beea44, 0x4bdecfa9, 0xf6bb4b60, 0xbebfbc70, 0x289b7ec6, 0xeaa127fa,
        0xd4ef3085, 0x04881d05, 0xd9d4d039, 0xe6db99e5, 0x1fa27cf8, 0xc4ac5665, 0xf4292244,
        0x432aff97, 0xab9423a7, 0xfc93a039, 0x655b59c3, 0x8f0ccc92, 0xffeff47d, 0x85845dd1,
        0x6fa87e4f, 0xfe2ce6e0, 0xa3014314, 0x4e0811a1, 0xf7537e82, 0xbd3af235, 0x2ad7d2bb,
        0xeb86d391,
    ];
    let bit_len = (input.len() as u64).wrapping_mul(8);
    let mut data = input.to_vec();
    data.push(0x80);
    while data.len() % 64 != 56 {
        data.push(0);
    }
    data.extend_from_slice(&bit_len.to_le_bytes());
    let mut state = [0x67452301u32, 0xefcdab89, 0x98badcfe, 0x10325476];
    for chunk in data.as_chunks::<64>().0 {
        let mut words = [0u32; 16];
        for (index, word) in words.iter_mut().enumerate() {
            *word = u32::from_le_bytes(chunk[index * 4..index * 4 + 4].try_into().unwrap());
        }
        let [mut a, mut b, mut c, mut d] = state;
        for index in 0..64 {
            let (function, word_index) = match index {
                0..=15 => ((b & c) | (!b & d), index),
                16..=31 => ((d & b) | (!d & c), (5 * index + 1) % 16),
                32..=47 => (b ^ c ^ d, (3 * index + 5) % 16),
                _ => (c ^ (b | !d), (7 * index) % 16),
            };
            let next = b.wrapping_add(
                a.wrapping_add(function)
                    .wrapping_add(TABLE[index])
                    .wrapping_add(words[word_index])
                    .rotate_left(SHIFT[index]),
            );
            (a, b, c, d) = (d, next, b, c);
        }
        state[0] = state[0].wrapping_add(a);
        state[1] = state[1].wrapping_add(b);
        state[2] = state[2].wrapping_add(c);
        state[3] = state[3].wrapping_add(d);
    }
    let mut digest = String::with_capacity(32);
    for word in state {
        for byte in word.to_le_bytes() {
            use std::fmt::Write;
            write!(digest, "{byte:02x}").unwrap();
        }
    }
    digest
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
    account_id: u32,
    ip: IpAddr,
    expires: Instant,
    reusable: bool,
    previous: Option<PreviousTicket>,
    presented_id: u32,
}

struct PreviousTicket {
    value: String,
    presented_id: u32,
    expires: Instant,
}

pub struct Lobby {
    server: Option<Server>,
    account: Option<LocalAccount>,
    sdk_account: Option<SdkAccount>,
    registration: Option<(u32, Arc<Option<PlayerState>>)>,
    ticket: Mutex<Option<Ticket>>,
    creation_id: Option<Box<dyn Fn() -> u32 + Send + Sync>>,
}

impl Lobby {
    pub fn sdk_channel(&self) -> Option<&str> {
        self.sdk_account.as_ref().map(SdkAccount::channel)
    }

    pub fn new(region: Region, address: SocketAddr, account: Option<LocalAccount>) -> Option<Self> {
        if account.is_some() && !address.ip().is_loopback() {
            return None;
        }
        Some(Self::with_advertised_address(region, address, account))
    }

    pub fn with_advertised_address(
        region: Region,
        address: SocketAddr,
        account: Option<LocalAccount>,
    ) -> Self {
        Self {
            server: (!address.ip().is_unspecified()).then(|| Server {
                ids: vec![SERVER_ID],
                name: format!("翔鶴 {}", region.code()),
                ip: address.ip().to_string(),
                port: u32::from(address.port()),
                state: 0,
                tag_state: Some(0),
                sort: Some(1),
                proxy_ip: Some(String::new()),
                proxy_port: Some(0),
            }),
            account,
            sdk_account: None,
            registration: None,
            ticket: Mutex::new(None),
            creation_id: None,
        }
    }

    pub fn with_sdk_advertised_address(
        region: Region,
        address: SocketAddr,
        account: SdkAccount,
    ) -> Self {
        let mut lobby = Self::with_advertised_address(region, address, None);
        lobby.sdk_account = Some(account);
        lobby
    }

    pub fn set_creation_reader(&mut self, reader: impl Fn() -> u32 + Send + Sync + 'static) {
        self.creation_id = Some(Box::new(reader));
    }

    pub fn enable_local_registration(&mut self, id: NonZeroU32, state: Arc<Option<PlayerState>>) {
        self.registration = Some((id.get(), state));
    }

    fn visible_id(&self, id: u32) -> u32 {
        self.creation_id.as_ref().map_or(id, |reader| reader())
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
            10_001 if frame.payload.len() <= 2048 => {
                let request = RegisterRequest::decode(frame.payload.as_slice()).ok()?;
                let result = self.register(peer.ip(), request).err().unwrap_or(0);
                (10_002, RegisterResponse { result }.encode_to_vec())
            }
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
                match request.login_type {
                    Some(LOCAL_LOGIN) if request.check_key.is_some() => {
                        match self.login(peer.ip(), request) {
                            Ok((id, ticket)) => {
                                response.result = 0;
                                response.account_id = id;
                                response.ticket = ticket;
                            }
                            Err(result) => response.result = result,
                        }
                    }
                    Some(SDK_LOGIN) => match self.sdk_login(peer.ip(), request) {
                        Ok((id, ticket)) => {
                            response.result = 0;
                            response.account_id = id;
                            response.ticket = ticket;
                        }
                        Err(result) => response.result = result,
                    },
                    _ => {}
                }
                (10_021, response.encode_to_vec())
            }
            10_022 if frame.payload.len() <= 2048 => {
                let request = JoinRequest::decode(frame.payload.as_slice()).ok()?;
                let result = self.join(peer.ip(), request)?;
                if let Some((id, _)) = &result {
                    *authenticated = Some(*id);
                }
                let (result_code, user_id, ticket) = match result {
                    Some((id, ticket)) => (0, self.visible_id(id), ticket),
                    None => (1, 0, String::new()),
                };
                (
                    10_023,
                    JoinResponse {
                        result: result_code,
                        user_id,
                        ticket,
                    }
                    .encode_to_vec(),
                )
            }
            10_802 => {
                use shokaku_core::packet::Required;
                use shokaku_core::proto::{Cs10802, Sc10803};
                if !crate::wire::has_fields(&frame.payload, Cs10802::REQUIRED) {
                    return None;
                }
                Cs10802::decode(frame.payload.as_slice()).ok()?;
                let server = self.server.as_ref()?;
                (
                    10_803,
                    Sc10803 {
                        gateway_ip: server.ip.clone(),
                        gateway_port: server.port,
                        proxy_ip: None,
                        proxy_port: None,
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

    fn register(&self, ip: IpAddr, request: RegisterRequest) -> Result<(), u32> {
        let (id, state) = self.registration.as_ref().ok_or(LOGIN_UNAVAILABLE)?;
        if !ip.is_loopback() {
            return Err(LOGIN_UNAVAILABLE);
        }
        let name = request
            .account
            .as_deref()
            .map(str::trim)
            .filter(|name| {
                !name.is_empty() && name.len() <= 128 && !name.chars().any(char::is_control)
            })
            .ok_or(INVALID_ACCOUNT)?;
        let password = request
            .password
            .as_deref()
            .filter(|value| value.len() <= 256)
            .ok_or(INVALID_PASSWORD)?;
        request.mail_box.ok_or(INVALID_ACCOUNT)?;
        let state = state.as_ref().as_ref().ok_or(LOGIN_UNAVAILABLE)?;
        let mut entropy = [0; 16];
        getrandom::fill(&mut entropy).map_err(|_| LOGIN_UNAVAILABLE)?;
        let salt = SaltString::encode_b64(&entropy).map_err(|_| LOGIN_UNAVAILABLE)?;
        let password_hash = Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map_err(|_| LOGIN_UNAVAILABLE)?
            .to_string();
        state
            .write(Some(*id), |doc| {
                if doc.local_registration.is_some() || doc.account_creation.is_some() {
                    return Err(INVALID_ACCOUNT);
                }
                doc.local_registration = Some(LocalRegistration {
                    name: name.to_owned(),
                    password_hash,
                });
                Ok(())
            })
            .ok_or(LOGIN_UNAVAILABLE)?
            .map_err(|error| match error {
                StoreError::Rejected(result) => result,
                _ => LOGIN_UNAVAILABLE,
            })
    }

    fn login(&self, ip: IpAddr, request: LoginRequest) -> Result<(u32, String), u32> {
        if !ip.is_loopback() {
            return Err(INVALID_ACCOUNT);
        }
        let registered = self.registration.as_ref().and_then(|(id, state)| {
            let credentials = state
                .as_ref()
                .as_ref()?
                .read(Some(*id), |doc| doc.local_registration.clone())??;
            Some((*id, credentials))
        });
        let (id, account_name, password_hash) = match (&self.account, &registered) {
            (Some(account), _) => (
                account.id(),
                account.name.as_str(),
                account.password_hash.as_str(),
            ),
            (None, Some((id, credentials))) => (
                *id,
                credentials.name.as_str(),
                credentials.password_hash.as_str(),
            ),
            (None, None) => return Err(INVALID_ACCOUNT),
        };
        let name = request.arg1.as_deref().ok_or(INVALID_ACCOUNT)?.trim();
        if name != account_name.trim() {
            return Err(INVALID_ACCOUNT);
        }
        let password = request
            .arg2
            .as_deref()
            .filter(|value| (self.account.is_none() || !value.is_empty()) && value.len() <= 256)
            .ok_or(INVALID_PASSWORD)?;
        let mut pending = self.ticket.try_lock().map_err(|_| LOGIN_UNAVAILABLE)?;
        let hash = PasswordHash::new(password_hash).map_err(|_| LOGIN_UNAVAILABLE)?;
        Argon2::default()
            .verify_password(password.as_bytes(), &hash)
            .map_err(|_| INVALID_PASSWORD)?;

        let mut entropy = [0; 16];
        getrandom::fill(&mut entropy).map_err(|_| LOGIN_UNAVAILABLE)?;
        let value = format!("{:032x}", u128::from_be_bytes(entropy));
        *pending = Some(Ticket {
            value: value.clone(),
            account_id: id,
            ip,
            expires: Instant::now() + Duration::from_secs(600),
            reusable: false,
            previous: None,
            presented_id: id,
        });
        Ok((id, value))
    }

    fn sdk_login(&self, ip: IpAddr, request: LoginRequest) -> Result<(u32, String), u32> {
        let account = self.sdk_account.as_ref().ok_or(INVALID_ACCOUNT)?;
        let channel = request.arg1.as_deref().ok_or(INVALID_ACCOUNT)?;
        let uid = request.arg2.as_deref().ok_or(INVALID_ACCOUNT)?;
        let expected_uid = uid_bytes(&account.uid);
        let received_uid = uid_bytes(uid);
        let uid_matches =
            bool::from(expected_uid.ct_eq(&received_uid)) && uid.len() == account.uid.len();
        if channel != account.channel || !valid_uid(uid) || !(account.trust_uid || uid_matches) {
            return Err(INVALID_ACCOUNT);
        }
        if !account.trust_uid {
            request
                .arg3
                .as_deref()
                .filter(|value| !value.is_empty() && value.len() <= 512)
                .ok_or(INVALID_ACCOUNT)?;
            let check_key = request.check_key.as_deref().ok_or(INVALID_ACCOUNT)?;
            let expected_key = md5_hex(format!("{channel}{SDK_LOGIN_SUFFIX}").as_bytes());
            if !bool::from(expected_key.as_bytes().ct_eq(check_key.as_bytes())) {
                return Err(INVALID_ACCOUNT);
            }
        }
        let mut pending = self.ticket.try_lock().map_err(|_| LOGIN_UNAVAILABLE)?;
        let mut entropy = [0; 16];
        getrandom::fill(&mut entropy).map_err(|_| LOGIN_UNAVAILABLE)?;
        let value = format!("{:032x}", u128::from_be_bytes(entropy));
        let visible_id = self.visible_id(account.id.get());
        *pending = Some(Ticket {
            value: value.clone(),
            account_id: account.id.get(),
            ip,
            expires: Instant::now() + Duration::from_secs(600),
            reusable: false,
            previous: None,
            presented_id: visible_id,
        });
        Ok((visible_id, value))
    }

    fn join(&self, ip: IpAddr, request: JoinRequest) -> Option<Option<(u32, String)>> {
        let ticket = request.ticket.as_deref()?;
        let account_id = request.account_id?;
        let server_id = request.server_id?;
        request.platform?;
        request.check_key?;
        request.device_id?;
        let mut pending = self.ticket.lock().unwrap_or_else(|e| e.into_inner());
        let Some(issued) = pending.as_mut() else {
            return Some(None);
        };
        let now = Instant::now();
        if server_id != SERVER_ID || issued.ip != ip || issued.expires <= now {
            return Some(None);
        }
        let id = issued.account_id;
        let current_matches = account_id == issued.presented_id
            && bool::from(issued.value.as_bytes().ct_eq(ticket.as_bytes()));
        if issued.reusable {
            if current_matches {
                issued.previous = None;
            } else if !issued.previous.as_ref().is_some_and(|previous| {
                account_id == previous.presented_id
                    && previous.expires > now
                    && bool::from(previous.value.as_bytes().ct_eq(ticket.as_bytes()))
            }) {
                return Some(None);
            }
            return Some(Some((id, issued.value.clone())));
        }
        if !current_matches {
            return Some(None);
        }
        let mut entropy = [0; 16];
        if getrandom::fill(&mut entropy).is_err() {
            return Some(None);
        }
        let value = format!("{:032x}", u128::from_be_bytes(entropy));
        issued.previous = Some(PreviousTicket {
            value: std::mem::replace(&mut issued.value, value.clone()),
            presented_id: issued.presented_id,
            expires: issued.expires.min(now + Duration::from_secs(30)),
        });
        issued.reusable = true;
        issued.presented_id = self.visible_id(id);
        issued.expires = now + Duration::from_secs(86400);
        Some(Some((id, value)))
    }
}

#[cfg(test)]
mod tests;

pub mod account_creation;
pub mod reflux;
pub(crate) mod routes;
pub mod secondary_password;
