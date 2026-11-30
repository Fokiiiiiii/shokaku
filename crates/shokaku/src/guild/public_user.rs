use crate::{packet::Packet, proto};

pub struct PublicGuildUserInfo;

impl Packet for PublicGuildUserInfo {
    const REQUEST: u16 = 60102;
    const RESPONSE: u16 = 60103;
    type Request = proto::Cs60102;
    type Response = proto::Sc60103;
}

pub fn route(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs60102,
) -> Option<proto::Sc60103> {
    if request.r#type != 0 {
        return None;
    }
    let logistics = ctx
        .player_state
        .and_then(|state| state.read(Some(commander.0), |doc| doc.guild_logistics.clone()))
        .flatten();
    let technologies = ctx
        .player_state
        .and_then(|state| state.read(Some(commander.0), |doc| doc.guild_weekly_technology.clone()))
        .flatten();
    let mut info = user_info(logistics.as_ref(), ctx.clock.unix_seconds());
    if let Some(technologies) = technologies {
        info.tech_id = technologies.technology_levels.values().copied().collect();
        info.weekly_task_flag = u32::from(
            technologies.active_task(ctx.clock.unix_seconds()) && technologies.weekly_task_claimed,
        );
    }
    Some(proto::Sc60103 { user_info: info })
}

fn user_info(
    logistics: Option<&crate::guild::logistics::GuildLogisticsState>,
    now: u32,
) -> proto::UserGuildInfo {
    let day = crate::guild::logistics::server_day(now);
    let current =
        logistics.filter(|state| state.donate_day == day && !state.donate_tasks.is_empty());
    proto::UserGuildInfo {
        donate_count: current.map_or(0, |state| state.donate_count),
        donate_tasks: current.map_or_else(
            || crate::guild::logistics::daily_tasks(day),
            |state| state.donate_tasks.clone(),
        ),
        benefit_time: logistics.map_or(0, |state| state.supply_claim_time),
        tech_id: Vec::new(),
        weekly_task_flag: 0,
        extra_donate: 0,
        extra_operation: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::route;
    use crate::{
        network::router::{Commander, Ctx, FixedClock},
        proto,
    };

    #[test]
    fn public_guild_user_info_starts_with_daily_donation_candidates() {
        let clock = FixedClock(0);
        let ctx = Ctx {
            player_state: None,
            grant: None,
            snapshot: None,
            gamedata: None,
            clock: &clock,
        };
        let response = route(&ctx, Commander(1), proto::Cs60102 { r#type: 0 }).unwrap();
        assert_eq!(response.user_info.donate_count, 0);
        assert_eq!(response.user_info.donate_tasks, [1, 2, 3]);
        assert_eq!(response.user_info.benefit_time, 0);
        assert!(response.user_info.tech_id.is_empty());
        assert_eq!(response.user_info.weekly_task_flag, 0);
        assert_eq!(response.user_info.extra_donate, 0);
        assert_eq!(response.user_info.extra_operation, 0);
    }

    #[test]
    fn guild_user_info_uses_saved_donations_and_resets_each_day() {
        let state = crate::guild::logistics::GuildLogisticsState {
            donate_day: 10,
            donate_count: 2,
            donate_tasks: vec![1, 2, 3],
            ..Default::default()
        };
        let today = super::user_info(Some(&state), 10 * 86_400);
        assert_eq!(today.donate_count, 2);
        assert_eq!(today.donate_tasks, [1, 2, 3]);
        let midnight = 11 * 86_400 - 9 * 3_600;
        assert_eq!(super::user_info(Some(&state), midnight - 1).donate_count, 2);
        let tomorrow = super::user_info(Some(&state), midnight);
        assert_eq!(tomorrow.donate_count, 0);
        assert_eq!(
            tomorrow.donate_tasks,
            crate::guild::logistics::daily_tasks(11)
        );
    }

    #[test]
    fn guild_user_info_restores_supply_claim_time() {
        let state = crate::guild::logistics::GuildLogisticsState {
            supply_claim_time: 123_456,
            ..Default::default()
        };
        let encoded = serde_json::to_vec(&state).unwrap();
        let restored = serde_json::from_slice(&encoded).unwrap();
        assert_eq!(
            super::user_info(Some(&restored), 200_000).benefit_time,
            123_456
        );
    }

    #[test]
    fn public_guild_user_info_rejects_unsupported_request_type() {
        let clock = FixedClock(0);
        let ctx = Ctx {
            player_state: None,
            grant: None,
            snapshot: None,
            gamedata: None,
            clock: &clock,
        };
        assert!(route(&ctx, Commander(1), proto::Cs60102 { r#type: 1 }).is_none());
    }
}
