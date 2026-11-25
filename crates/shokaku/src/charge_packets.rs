use crate::{
    inventory::{Drop as InventoryDrop, DropKind, Inventory},
    packet::Packet,
    proto::*,
    router::{Commander, Ctx, Reply},
};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

const PAYMENT_DISABLED: u32 = 5002;
const MING_SHI_EXP_PER_TAP: u32 = 5;
const MING_SHI_DAILY_TAPS: u32 = 2;
const EXCHANGE_CODE: &str = "SHOKAKU";
const EXCHANGE_REWARD_RESOURCE: u32 = 1;
const EXCHANGE_REWARD_COUNT: u64 = 1000;
const RESULT_FAILED: u32 = 1;
const RESULT_CODE_REDEEMED: u32 = 7;
const RESULT_CODE_UNKNOWN: u32 = 20;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChargeState {
    #[serde(default)]
    pub ming_shi_exp_added: u32,
    #[serde(default)]
    pub ming_shi_taps: u32,
    #[serde(default)]
    pub ming_shi_day: i64,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub redeemed_codes: BTreeSet<String>,
}

impl ChargeState {
    pub fn valid(&self) -> bool {
        self.ming_shi_taps <= MING_SHI_DAILY_TAPS
            && self.ming_shi_exp_added <= 1_000_000
            && self.redeemed_codes.len() <= 256
            && self
                .redeemed_codes
                .iter()
                .all(|code| !code.is_empty() && code.len() <= 64)
    }
}

pub struct Charge;
pub struct Confirm;
pub struct ClickMingShi;
pub struct ExchangeCode;
pub struct ChargeFailed;
pub struct RefundCharge;

impl Packet for Charge {
    const REQUEST: u16 = 11501;
    const RESPONSE: u16 = 11502;
    type Request = Cs11501;
    type Response = Sc11502;
}

impl Packet for Confirm {
    const REQUEST: u16 = 11504;
    const RESPONSE: u16 = 11505;
    type Request = Cs11504;
    type Response = Sc11505;
}

impl Packet for ClickMingShi {
    const REQUEST: u16 = 11506;
    const RESPONSE: u16 = 11507;
    type Request = Cs11506;
    type Response = Sc11507;
}

impl Packet for ExchangeCode {
    const REQUEST: u16 = 11508;
    const RESPONSE: u16 = 11509;
    type Request = Cs11508;
    type Response = Sc11509;
}

impl Packet for ChargeFailed {
    const REQUEST: u16 = 11510;
    const RESPONSE: u16 = 0;
    type Request = Cs11510;
    type Response = Sc11509;
}

impl Packet for RefundCharge {
    const REQUEST: u16 = 11513;
    const RESPONSE: u16 = 11514;
    type Request = Cs11513;
    type Response = Sc11514;
}

pub fn charge(_: &Ctx<'_>, _: Commander, _: Cs11501) -> Option<Sc11502> {
    Some(Sc11502 {
        result: PAYMENT_DISABLED,
        pay_id: String::new(),
        url: String::new(),
        order_sign: String::new(),
    })
}

pub fn confirm(_: &Ctx<'_>, _: Commander, _: Cs11504) -> Option<Sc11505> {
    Some(Sc11505 {
        result: RESULT_FAILED,
        shop_id: 0,
        gem: 0,
        gem_free: 0,
    })
}

fn server_day(region: &str, now: u32) -> i64 {
    let offset = match crate::login::Region::parse(region) {
        Some(crate::login::Region::Jp | crate::login::Region::Kr) => 1_606_057_200i64,
        Some(crate::login::Region::Cn | crate::login::Region::Tw) => 1_606_060_800i64,
        Some(crate::login::Region::En) => 1_606_114_800i64,
        None => 0,
    };
    (i64::from(now) - offset).div_euclid(86_400)
}

pub fn click_ming_shi(ctx: &Ctx<'_>, commander: Commander, request: Cs11506) -> Option<Sc11507> {
    if request.state != 0 {
        return Some(Sc11507 {
            result: RESULT_FAILED,
        });
    }
    let Some(state) = ctx.player_state else {
        return Some(Sc11507 {
            result: RESULT_FAILED,
        });
    };
    let now = ctx.clock.unix_seconds();
    let day = state.read(Some(commander.0), |doc| server_day(&doc.region, now))?;
    let result = state.write(Some(commander.0), |doc| {
        let charge = doc.charge_state.get_or_insert_with(ChargeState::default);
        if charge.ming_shi_day != day {
            charge.ming_shi_day = day;
            charge.ming_shi_taps = 0;
        }
        if charge.ming_shi_taps >= MING_SHI_DAILY_TAPS {
            return Ok::<_, ()>(false);
        }
        charge.ming_shi_taps += 1;
        charge.ming_shi_exp_added = charge
            .ming_shi_exp_added
            .saturating_add(MING_SHI_EXP_PER_TAP);
        Ok::<_, ()>(true)
    })?;
    Some(Sc11507 {
        result: if matches!(result, Ok(true)) {
            0
        } else {
            RESULT_FAILED
        },
    })
}

pub fn exchange_code(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: Cs11508,
) -> Option<Reply<Sc11509>> {
    let Some(state) = ctx.player_state else {
        return Some(Reply::from(Sc11509 {
            result: RESULT_CODE_UNKNOWN,
        }));
    };
    let code = request.key.trim().to_ascii_uppercase();
    let result = state.write(Some(commander.0), |doc| {
        if code != EXCHANGE_CODE {
            return Ok::<_, u32>((RESULT_CODE_UNKNOWN, None));
        }
        let charge = doc.charge_state.get_or_insert_with(ChargeState::default);
        if charge.redeemed_codes.contains(&code) {
            return Ok::<_, u32>((RESULT_CODE_REDEEMED, None));
        }
        let snapshot = ctx.snapshot.ok_or(RESULT_FAILED)?;
        let resources = snapshot.payload(11003).ok_or(RESULT_FAILED)?;
        let items = snapshot.payload(15001).ok_or(RESULT_FAILED)?;
        let inventory = Inventory::from_login(resources, items).ok_or(RESULT_FAILED)?;
        let next = inventory
            .grant(
                &doc.inventory.clone().unwrap_or_default(),
                &[InventoryDrop {
                    kind: DropKind::Resource,
                    id: EXCHANGE_REWARD_RESOURCE,
                    count: EXCHANGE_REWARD_COUNT,
                }],
            )
            .map_err(|_| RESULT_FAILED)?;
        let effective = inventory.effective(&next);
        let projected =
            crate::inventory::project_resources(resources, &effective).ok_or(RESULT_FAILED)?;
        let resource_list = Sc11003::decode(projected.as_slice())
            .map_err(|_| RESULT_FAILED)?
            .resource_list;
        charge.redeemed_codes.insert(code.clone());
        doc.inventory = Some(next);
        Ok::<_, u32>((0, Some(resource_list)))
    });
    let (result, resources) = result.and_then(Result::ok).unwrap_or((RESULT_FAILED, None));
    let reply = Reply::from(Sc11509 { result });
    Some(match resources {
        Some(resource_list) => reply.with_push(11004, &Sc11004 { resource_list }),
        None => reply,
    })
}

pub fn charge_failed(_: &Ctx<'_>, _: Commander, _: Option<Cs11510>) {}

pub fn refund_charge(_: &Ctx<'_>, _: Commander, _: Cs11513) -> Option<Sc11514> {
    Some(Sc11514 {
        result: PAYMENT_DISABLED,
        pay_id: String::new(),
        url: String::new(),
        order_sign: String::new(),
    })
}

pub fn router(router: crate::router::Router) -> crate::router::Router {
    router
        .authed::<Charge, _>(charge)
        .authed::<Confirm, _>(confirm)
        .authed::<ClickMingShi, _>(click_ming_shi)
        .authed_with_pushes::<ExchangeCode, _>(exchange_code)
        .authed_silent::<ChargeFailed, _>(charge_failed)
        .authed::<RefundCharge, _>(refund_charge)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        login::Region,
        player::{commander_lookup::AuthenticatedProfile, state::PlayerState},
        router::FixedClock,
    };
    use std::{
        fs,
        path::PathBuf,
        sync::atomic::{AtomicUsize, Ordering},
    };

    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let path = std::env::temp_dir().join(format!(
                "charge-packets-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn player() -> (TempDir, PlayerState) {
        let temp = TempDir::new();
        let path = temp.0.join("state.json");
        fs::write(&path, r#"{"region":"JP","account_id":77,"commander_id":77,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined"}"#).unwrap();
        let profile = AuthenticatedProfile {
            account_id: 77,
            commander_id: 77,
            level: 1,
        };
        let state = PlayerState::load(&path, Region::Jp, profile, &Default::default()).unwrap();
        (temp, state)
    }

    #[test]
    fn ming_shi_taps_are_saved_and_reset_at_server_midnight() {
        let (_temp, player) = player();
        let request = Cs11506 { state: 0 };
        let first_clock = FixedClock(1_606_057_200 + 100);
        let first_ctx = Ctx {
            player_state: Some(&player),
            grant: None,
            snapshot: None,
            gamedata: None,
            clock: &first_clock,
        };
        assert_eq!(
            click_ming_shi(&first_ctx, Commander(77), request.clone())
                .unwrap()
                .result,
            0
        );
        assert_eq!(
            click_ming_shi(&first_ctx, Commander(77), request.clone())
                .unwrap()
                .result,
            0
        );
        assert_eq!(
            click_ming_shi(&first_ctx, Commander(77), request.clone())
                .unwrap()
                .result,
            1
        );
        let saved = player
            .read(Some(77), |doc| doc.charge_state.clone().unwrap())
            .unwrap();
        assert_eq!(saved.ming_shi_exp_added, 10);
        assert_eq!(saved.ming_shi_taps, 2);

        let next_day_clock = FixedClock(1_606_057_200 + 86_400);
        let next_day_ctx = Ctx {
            clock: &next_day_clock,
            ..first_ctx
        };
        assert_eq!(
            click_ming_shi(&next_day_ctx, Commander(77), request)
                .unwrap()
                .result,
            0
        );
        let saved = player
            .read(Some(77), |doc| doc.charge_state.clone().unwrap())
            .unwrap();
        assert_eq!(saved.ming_shi_exp_added, 15);
        assert_eq!(saved.ming_shi_taps, 1);
    }

    #[test]
    fn exchange_code_unknown_result_matches_client_gametip() {
        let (_temp, player) = player();
        let clock = FixedClock(1);
        let ctx = Ctx {
            player_state: Some(&player),
            grant: None,
            snapshot: None,
            gamedata: None,
            clock: &clock,
        };
        let response = exchange_code(
            &ctx,
            Commander(77),
            Cs11508 {
                key: "not-a-code".to_owned(),
                platform: String::new(),
            },
        )
        .unwrap();
        assert_eq!(response.response.result, RESULT_CODE_UNKNOWN);
    }
}
