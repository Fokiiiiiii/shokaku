use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    player::{document::Membership, store::StoreError},
    proto::{Cs60010, Sc60011},
};

const INVALID_REQUEST: u32 = 1;
const GUILD_WAIT_SECONDS: u32 = 86_400;

pub struct DissolveGuild;

impl Packet for DissolveGuild {
    const REQUEST: u16 = 60010;
    const RESPONSE: u16 = 60011;
    type Request = Cs60010;
    type Response = Sc60011;
}

pub fn dissolve(ctx: &Ctx<'_>, commander: Commander, request: Cs60010) -> Option<Sc60011> {
    let state = ctx.player_state?;
    let result = state.write(Some(commander.0), |document| {
        let guild = document.guild.as_ref().ok_or(())?;
        if document.commander_id != commander.0
            || !matches!(document.guild_membership, Membership::Joined)
            || request.id == 0
            || guild.id != request.id
            || guild.id != commander.0
        {
            return Err(());
        }
        document.guild = None;
        if let Some(requests) = document.guild_requests.as_mut() {
            let reports = std::mem::take(&mut requests.reports);
            *requests = crate::guild::requests::GuildRequestState {
                reports,
                ..Default::default()
            };
        }
        if let Some(logistics) = document.guild_logistics.as_mut() {
            logistics.clear_guild();
        }
        if let Some(weekly) = document.guild_weekly_technology.as_mut() {
            let levels = std::mem::take(&mut weekly.technology_levels);
            *weekly = crate::guild::weekly_technology::GuildWeeklyTechnologyState {
                technology_levels: levels,
                ..Default::default()
            };
        }
        document.guild_membership = Membership::NotJoined;
        let wait_until = ctx.clock.unix_seconds().saturating_add(GUILD_WAIT_SECONDS);
        document.guild_wait_until = Some(
            document
                .guild_wait_until
                .unwrap_or_default()
                .max(wait_until),
        );
        Ok::<_, ()>(())
    });
    let result = match result? {
        Ok(()) => 0,
        Err(StoreError::Rejected(())) | Err(StoreError::Persist(_)) => INVALID_REQUEST,
    };
    Some(Sc60011 { result })
}
