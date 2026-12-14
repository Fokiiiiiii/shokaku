use crate::{
    login::{Region, new_account::starter_ships},
    network::router::{Commander, Ctx},
    packet::Packet,
    player::store::StoreError,
};
use prost::Message;
use serde::{Deserialize, Serialize};

const INVALID: u32 = 1;
const DATABASE_BUSY: u32 = 18;

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccountCreation {
    pub id: u32,
    pub name: String,
    pub ship_id: u32,
    pub created_at: u32,
}

impl AccountCreation {
    pub fn snapshot(
        &self,
        region: Region,
        data: Option<&crate::player::gamedata::GameData>,
    ) -> Option<super::snapshot::Snapshot> {
        let account = super::new_account::NewAccount {
            name: self.name.clone(),
            ship_id: self.ship_id,
            account_id: self.id,
            now: self.created_at,
        };
        match data {
            Some(data) => super::new_account::generate_created(account, data, region),
            None => super::new_account::generate_created_without_data(account, region),
        }
    }
    pub fn valid(&self, region: Region, account_id: u32) -> bool {
        self.id == account_id
            && self.id != 0
            && self.created_at != 0
            && starter_ships(region).contains(&self.ship_id)
            && valid_name(&self.name)
    }
}

fn valid_name(name: &str) -> bool {
    if !(4..=14).contains(&name.chars().count())
        || name.len() > 56
        || name.chars().any(char::is_control)
        || name.trim() != name
    {
        return false;
    }
    let name = name.to_uppercase();
    let mut legal = Vec::new();
    for word in include_str!("account_creation_legal_words.txt").lines() {
        let word = word.to_uppercase();
        legal.extend(
            name.match_indices(&word)
                .map(|(start, matched)| (start, start + matched.len())),
        );
    }
    !include_str!("account_creation_words.txt")
        .lines()
        .any(|word| {
            let word = word.to_uppercase();
            name.match_indices(&word).any(|(start, matched)| {
                !legal
                    .iter()
                    .any(|&(left, right)| left <= start && start + matched.len() <= right)
            })
        })
}

#[derive(Clone, PartialEq, Message)]
pub struct Request {
    #[prost(string, required, tag = "1")]
    pub nick_name: String,
    #[prost(uint32, required, tag = "2")]
    pub ship_id: u32,
    #[prost(string, required, tag = "3")]
    pub device_id: String,
}
impl crate::packet::Required for Request {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}
#[derive(Clone, PartialEq, Message)]
pub struct Response {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub user_id: u32,
}
pub struct Create;
impl Packet for Create {
    const REQUEST: u16 = 10024;
    const RESPONSE: u16 = 10025;
    type Request = Request;
    type Response = Response;
    fn failure_response() -> Option<Self::Response> {
        Some(Response {
            result: INVALID,
            user_id: 0,
        })
    }
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, req: Request) -> Option<Response> {
    let state = ctx.player_state?;
    let result = state.create_login(commander.0, ctx.grant, ctx.gamedata, |doc| {
        let region = Region::parse(&doc.region).ok_or(INVALID)?;
        if ctx.snapshot.is_some()
            || doc.account_creation.is_some()
            || !valid_name(&req.nick_name)
            || !starter_ships(region).contains(&req.ship_id)
            || req.device_id.len() > 2048
        {
            return Err(INVALID);
        }
        let creation = AccountCreation {
            id: commander.0,
            name: req.nick_name,
            ship_id: req.ship_id,
            created_at: ctx.clock.unix_seconds(),
        };
        let account = super::new_account::NewAccount {
            name: creation.name.clone(),
            ship_id: creation.ship_id,
            account_id: creation.id,
            now: creation.created_at,
        };
        let snapshot = match ctx.gamedata {
            Some(data) => super::new_account::generate_created(account, data, region),
            None => super::new_account::generate_created_without_data(account, region),
        }
        .ok_or(INVALID)?;
        doc.account_creation = Some(creation);
        Ok(snapshot)
    })?;
    Some(match result {
        Ok(()) => Response {
            result: 0,
            user_id: commander.0,
        },
        Err(StoreError::Rejected(code)) => Response {
            result: code,
            user_id: 0,
        },
        Err(StoreError::Persist(_)) => Response {
            result: DATABASE_BUSY,
            user_id: 0,
        },
    })
}
