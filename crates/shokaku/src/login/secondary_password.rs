use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::*,
};
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier, password_hash::SaltString};
use serde::{Deserialize, Serialize};

pub struct KeyGroup;
impl Packet for KeyGroup {
    const REQUEST: u16 = 11_515;
    const RESPONSE: u16 = 11_516;
    type Request = Cs11515;
    type Response = Sc11516;
}

pub struct EmojiInfo;
impl Packet for EmojiInfo {
    const REQUEST: u16 = 11_601;
    const RESPONSE: u16 = 11_602;
    type Request = Cs11601;
    type Response = Sc11602;
}

pub struct Fetch;
impl Packet for Fetch {
    const REQUEST: u16 = 11_603;
    const RESPONSE: u16 = 11_604;
    type Request = Cs11603;
    type Response = Sc11604;
}

pub struct Set;
impl Packet for Set {
    const REQUEST: u16 = 11_605;
    const RESPONSE: u16 = 11_606;
    type Request = Cs11605;
    type Response = Sc11606;
}

pub struct Settings;
impl Packet for Settings {
    const REQUEST: u16 = 11_607;
    const RESPONSE: u16 = 11_608;
    type Request = Cs11607;
    type Response = Sc11608;
}

pub struct Confirm;
impl Packet for Confirm {
    const REQUEST: u16 = 11_609;
    const RESPONSE: u16 = 11_610;
    type Request = Cs11609;
    type Response = Sc11610;
}

const SECONDARY_SYSTEM_MAX: u32 = 4;
const SECONDARY_NOTICE_MAX: usize = 32;
const SECONDARY_MAX_FAILS: u32 = 5;
const SECONDARY_LOCK_SECONDS: u32 = 3600;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SecondaryPasswordState {
    pub password: String,
    pub system_list: Vec<u32>,
    pub notice: String,
    #[serde(default)]
    pub fail_count: u32,
    #[serde(default)]
    pub fail_cd: u32,
}

impl SecondaryPasswordState {
    pub fn valid(&self) -> bool {
        valid_systems(&self.system_list)
            && (is_legacy_password(&self.password)
                || (self.password.len() <= 256
                    && PasswordHash::new(&self.password)
                        .is_ok_and(|hash| hash.algorithm.as_str() == "argon2id")))
            && self.notice.chars().count() <= SECONDARY_NOTICE_MAX
            && self.fail_count <= SECONDARY_MAX_FAILS
    }
}

pub fn key_group(_ctx: &Ctx<'_>, _commander: Commander, _request: Cs11515) -> Option<Sc11516> {
    Some(Sc11516 {
        group: String::new(),
    })
}

pub fn emoji_info(ctx: &Ctx<'_>, commander: Commander, _request: Cs11601) -> Option<Sc11602> {
    use prost::Message;
    let mut emoji_list: Vec<u32> = ctx
        .player_state
        .and_then(|state| state.read(Some(commander.0), |doc| doc.unlocked_emojis.clone()))
        .flatten()
        .map(|ids| ids.into_iter().collect())
        .or_else(|| {
            let snapshot = ctx.snapshot?;
            Some(Sc11602::decode(snapshot.payload(11602)?).ok()?.emoji_list)
        })
        .unwrap_or_default();
    if let Some(data) = ctx.gamedata.filter(|data| !data.emoji_templates.is_empty()) {
        emoji_list.retain(|id| {
            data.emoji_templates
                .get(id)
                .and_then(|row| row.get("achieve"))
                .and_then(serde_json::Value::as_u64)
                == Some(1)
        });
    }
    emoji_list.retain(|id| *id != 0);
    emoji_list.sort_unstable();
    emoji_list.dedup();
    Some(Sc11602 { emoji_list })
}

pub fn fetch(ctx: &Ctx<'_>, commander: Commander, _request: Cs11603) -> Option<Sc11604> {
    let state = ctx.player_state?;
    let now = ctx.clock.unix_seconds();
    let saved = state
        .write(Some(commander.0), |doc| {
            if let Some(saved) = doc.secondary_password.as_mut() {
                expire_lock(saved, now);
                migrate_password(saved).ok_or(())?;
            }
            Ok::<_, ()>(doc.secondary_password.clone())
        })?
        .ok()?;
    Some(match saved {
        Some(saved) => Sc11604 {
            state: 1,
            system_list: saved.system_list,
            fail_count: Some(saved.fail_count),
            fail_cd: Some(saved.fail_cd),
            notice: Some(saved.notice),
        },
        None => Sc11604 {
            state: 0,
            system_list: Vec::new(),
            fail_count: Some(0),
            fail_cd: Some(0),
            notice: Some(String::new()),
        },
    })
}

pub fn set(ctx: &Ctx<'_>, commander: Commander, request: Cs11605) -> Option<Sc11606> {
    let state = ctx.player_state?;
    let accepted = state.write(Some(commander.0), |doc| {
        if doc.secondary_password.is_some() || !valid_request(&request) {
            return Err(());
        }
        doc.secondary_password = Some(SecondaryPasswordState {
            password: hash_password(&request.password).ok_or(())?,
            system_list: request.system_list,
            notice: request.notice,
            fail_count: 0,
            fail_cd: 0,
        });
        Ok(())
    })?;
    Some(Sc11606 {
        result: if accepted.is_ok() { 0 } else { 1 },
    })
}

pub fn settings(ctx: &Ctx<'_>, commander: Commander, request: Cs11607) -> Option<Sc11608> {
    let Some(state) = ctx.player_state else {
        return Some(Sc11608 { result: 1 });
    };
    let now = ctx.clock.unix_seconds();
    let result = state.write(Some(commander.0), |doc| {
        if !valid_systems(&request.system_list) {
            return Err(());
        }
        let Some(saved) = doc.secondary_password.as_mut() else {
            return Err(());
        };
        if saved.fail_cd > now {
            return Ok(40);
        }
        if !check_password(saved, &request.password, now) {
            return Ok(9);
        }
        if request.system_list.is_empty() {
            doc.secondary_password = None;
        } else {
            saved.system_list = request.system_list;
        }
        Ok(0)
    })?;
    Some(Sc11608 {
        result: result.unwrap_or(1),
    })
}

pub fn confirm(ctx: &Ctx<'_>, commander: Commander, request: Cs11609) -> Option<Sc11610> {
    let now = ctx.clock.unix_seconds();
    let state = ctx.player_state?;
    let result = state.write(Some(commander.0), |doc| -> Result<u32, ()> {
        let Some(saved) = doc.secondary_password.as_mut() else {
            return Ok(1);
        };
        if saved.fail_cd > now {
            return Ok(40);
        }
        if check_password(saved, &request.password, now) {
            Ok(0)
        } else {
            Ok(9)
        }
    })?;
    Some(Sc11610 {
        result: result.ok()?,
    })
}

fn valid_systems(systems: &[u32]) -> bool {
    systems.len() <= SECONDARY_SYSTEM_MAX as usize
        && systems
            .iter()
            .all(|system| (1..=SECONDARY_SYSTEM_MAX).contains(system))
        && systems
            .iter()
            .enumerate()
            .all(|(index, system)| !systems[..index].contains(system))
}

fn is_legacy_password(password: &str) -> bool {
    password.len() == 6 && password.bytes().all(|byte| byte.is_ascii_digit())
}

fn hash_password(password: &str) -> Option<String> {
    let mut entropy = [0u8; 16];
    getrandom::fill(&mut entropy).ok()?;
    let salt = SaltString::encode_b64(&entropy).ok()?;
    Some(
        Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .ok()?
            .to_string(),
    )
}

fn migrate_password(saved: &mut SecondaryPasswordState) -> Option<()> {
    if is_legacy_password(&saved.password) {
        saved.password = hash_password(&saved.password)?;
    }
    Some(())
}

fn expire_lock(saved: &mut SecondaryPasswordState, now: u32) {
    if saved.fail_cd != 0 && saved.fail_cd <= now {
        saved.fail_cd = 0;
        saved.fail_count = 0;
    }
}

fn check_password(saved: &mut SecondaryPasswordState, password: &str, now: u32) -> bool {
    if saved.fail_cd > now {
        return false;
    }
    expire_lock(saved, now);
    let matches = if is_legacy_password(&saved.password) {
        saved.password == password
    } else {
        PasswordHash::new(&saved.password).is_ok_and(|hash| {
            Argon2::default()
                .verify_password(password.as_bytes(), &hash)
                .is_ok()
        })
    };
    if migrate_password(saved).is_none() {
        return false;
    }
    if matches {
        saved.fail_count = 0;
        true
    } else {
        saved.fail_count = saved.fail_count.saturating_add(1);
        if saved.fail_count >= SECONDARY_MAX_FAILS {
            saved.fail_cd = now.saturating_add(SECONDARY_LOCK_SECONDS);
        }
        false
    }
}

fn valid_request(request: &Cs11605) -> bool {
    request.password.len() == 6
        && request.password.bytes().all(|byte| byte.is_ascii_digit())
        && !request.system_list.is_empty()
        && valid_systems(&request.system_list)
        && request.notice.chars().count() <= SECONDARY_NOTICE_MAX
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(password: &str, systems: Vec<u32>, notice: &str) -> Cs11605 {
        Cs11605 {
            password: password.into(),
            system_list: systems,
            notice: notice.into(),
        }
    }

    #[test]
    fn legacy_password_is_migrated_and_lock_expires() {
        let mut saved = SecondaryPasswordState {
            password: "123456".into(),
            system_list: vec![1],
            notice: String::new(),
            fail_count: 5,
            fail_cd: 100,
        };
        expire_lock(&mut saved, 100);
        migrate_password(&mut saved).unwrap();
        assert_ne!(saved.password, "123456");
        assert!(saved.valid());
        assert_eq!((saved.fail_count, saved.fail_cd), (0, 0));
        assert!(check_password(&mut saved, "123456", 100));
        assert!(!check_password(&mut saved, "000000", 100));
    }

    #[test]
    fn accepts_ui_secondary_password_settings() {
        assert!(valid_request(&request("012345", vec![1, 2, 3, 4], "hint")));
    }

    #[test]
    fn rejects_invalid_or_repeated_secondary_password_settings() {
        assert!(!valid_request(&request("abc123", vec![1], "hint")));
        assert!(!valid_request(&request("123456", vec![], "hint")));
        assert!(!valid_request(&request("123456", vec![1, 1], "hint")));
        assert!(!valid_request(&request("123456", vec![5], "hint")));
        assert!(!valid_request(&request("123456", vec![1], &"a".repeat(33))));
    }
}
