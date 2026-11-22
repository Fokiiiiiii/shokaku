#![forbid(unsafe_code)]

pub mod bootstrap;
pub mod fleet;
pub mod gamedata;
pub mod heartbeat;
pub mod login;
pub mod player;
pub mod router;
pub mod session;
pub mod ship_lock;
pub mod ship_preference;
pub mod ship_rename;
#[cfg(test)]
pub(crate) mod testkit;
pub mod transport;
pub use shokaku_core::{packet, proto, protocol, wire};
pub mod inventory;
pub mod player_rename;
pub mod random_flagship;
pub mod ship_count;
pub mod ship_like;
pub mod ship_skin;

pub mod routes;
