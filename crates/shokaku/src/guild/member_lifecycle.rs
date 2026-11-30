use crate::{
    network::router::{Commander, Ctx, Reply},
    packet::Packet,
    player::{document::Membership, store::StoreError},
    proto::{self, Cs60018, Cs60020, Cs60022, Cs60024, Sc60019, Sc60021, Sc60023, Sc60025},
};
use prost::Message;

const INVALID: u32 = 1;
const GUILD_FULL: u32 = 4306;
const GUILD_WAIT_SECONDS: u32 = 86_400;
const MAX_GUILD_MEMBERS: usize = 40;

pub struct Quit;
pub struct AcceptRequest;
pub struct RejectRequest;
pub struct GuildList;

impl Packet for Quit {
    const REQUEST: u16 = 60018;
    const RESPONSE: u16 = 60019;
    type Request = Cs60018;
    type Response = Sc60019;
}

impl Packet for AcceptRequest {
    const REQUEST: u16 = 60020;
    const RESPONSE: u16 = 60021;
    type Request = Cs60020;
    type Response = Sc60021;
}

impl Packet for RejectRequest {
    const REQUEST: u16 = 60022;
    const RESPONSE: u16 = 60023;
    type Request = Cs60022;
    type Response = Sc60023;
}

impl Packet for GuildList {
    const REQUEST: u16 = 60024;
    const RESPONSE: u16 = 60025;
    type Request = Cs60024;
    type Response = Sc60025;
}

pub fn quit(ctx: &Ctx<'_>, commander: Commander, request: Cs60018) -> Option<Sc60019> {
    let state = ctx.player_state?;
    let now = ctx.clock.unix_seconds();
    let result = state.write(Some(commander.0), |document| {
        if document.commander_id != commander.0
            || !matches!(document.guild_membership, Membership::Joined)
        {
            return Err(INVALID);
        }
        let Some(bytes) = document.guild_info.as_deref() else {
            return Err(INVALID);
        };
        let mut info = proto::Sc60000::decode(bytes).map_err(|_| INVALID)?;
        if info.guild.base.id != request.id {
            return Err(INVALID);
        }
        remove_member(&mut info.guild, commander.0)?;
        document.guild_directory.insert(
            info.guild.base.id,
            super::guild_profile::encode_saved(&info, document.guild_info.as_deref()),
        );
        document.guild_info = None;
        document.guild_membership = Membership::NotJoined;
        document.guild_wait_until = Some(now.saturating_add(GUILD_WAIT_SECONDS));
        document.guild_impeacher = None;
        if let Some(logistics) = &mut document.guild_logistics {
            logistics.clear_guild();
        }
        Ok(())
    });
    Some(Sc60019 {
        result: match result? {
            Ok(()) => 0,
            Err(StoreError::Rejected(code)) => code,
            Err(StoreError::Persist(_)) => INVALID,
        },
    })
}

pub fn accept_request(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: Cs60020,
) -> Option<Reply<Sc60021>> {
    let state = ctx.player_state?;
    let now = ctx.clock.unix_seconds();
    let result = state.write(Some(commander.0), |document| {
        if request.player_id == 0
            || document.commander_id != commander.0
            || !matches!(document.guild_membership, Membership::Joined)
        {
            return Err(INVALID);
        }
        let mut envelope = document
            .guild_info
            .as_deref()
            .and_then(|bytes| proto::Sc60000::decode(bytes).ok())
            .or_else(|| {
                document
                    .guild
                    .as_ref()
                    .map(super::creation::created_guild_info)
            })
            .ok_or(INVALID)?;
        let guild = &mut envelope.guild;
        if !guild
            .member
            .iter()
            .any(|member| member.id == commander.0 && matches!(member.duty, 1 | 2))
        {
            return Err(INVALID);
        }
        if guild
            .member
            .iter()
            .any(|member| member.id == request.player_id)
        {
            return Err(INVALID);
        }
        if guild.member.len() >= guild_member_capacity(guild.base.level) {
            return Err(GUILD_FULL);
        }
        let application = document
            .guild_incoming
            .get_mut(&guild.base.id)
            .and_then(|incoming| incoming.remove(&request.player_id))
            .and_then(|bytes| proto::MsgInfo::decode(bytes.as_slice()).ok())
            .filter(|application| application.player.id == request.player_id)
            .ok_or(INVALID)?;
        let member = proto::MemberInfo {
            liveness: 0,
            duty: 5,
            id: request.player_id,
            name: application.player.name,
            lv: application.player.lv,
            adv: String::new(),
            online: 0,
            pre_online_time: 0,
            display: application.player.display,
            join_time: now,
        };
        let log = proto::LogInfo {
            cmd: 1,
            time: now,
            user_id: request.player_id,
            name: member.name.clone(),
            arg1: None,
        };
        guild.member.push(member.clone());
        guild.log.push(log.clone());
        guild.base.member_count = guild.member.len() as u32;
        document.guild_info = Some(super::guild_profile::encode_saved(
            &envelope,
            document.guild_info.as_deref(),
        ));
        Ok((member, log))
    });
    let (result, push) = match result? {
        Ok((member, log)) => (
            0,
            Some(proto::Sc60031 {
                member_list: vec![member],
                log_list: vec![log],
            }),
        ),
        Err(StoreError::Rejected(code)) => (code, None),
        Err(StoreError::Persist(_)) => (INVALID, None),
    };
    let reply = Reply::from(Sc60021 { result });
    Some(match push {
        Some(push) => reply.with_push(60031, &push),
        None => reply,
    })
}

pub fn reject_request(ctx: &Ctx<'_>, commander: Commander, request: Cs60022) -> Option<Sc60023> {
    let state = ctx.player_state?;
    let result = state.write(Some(commander.0), |document| {
        if request.player_id == 0
            || document.commander_id != commander.0
            || !matches!(document.guild_membership, Membership::Joined)
        {
            return Err(INVALID);
        }
        let info = document
            .guild_info
            .as_deref()
            .and_then(|bytes| proto::Sc60000::decode(bytes).ok())
            .or_else(|| {
                document
                    .guild
                    .as_ref()
                    .map(super::creation::created_guild_info)
            })
            .ok_or(INVALID)?;
        if !info
            .guild
            .member
            .iter()
            .any(|member| member.id == commander.0 && matches!(member.duty, 1 | 2))
        {
            return Err(INVALID);
        }
        document
            .guild_incoming
            .get_mut(&info.guild.base.id)
            .and_then(|incoming| incoming.remove(&request.player_id))
            .ok_or(INVALID)?;
        Ok(())
    });
    Some(Sc60023 {
        result: match result? {
            Ok(()) => 0,
            Err(StoreError::Rejected(code)) => code,
            Err(StoreError::Persist(_)) => INVALID,
        },
    })
}

pub fn guild_list(ctx: &Ctx<'_>, commander: Commander, request: Cs60024) -> Option<Sc60025> {
    if request.r#type != 0 {
        return None;
    }
    let guild_list = ctx.player_state?.read(Some(commander.0), |doc| {
        super::search_shop::directory(ctx, doc)
    })?;
    Some(Sc60025 { guild_list })
}

fn remove_member(guild: &mut proto::GuildInfo, commander_id: u32) -> Result<(), u32> {
    let Some(index) = guild
        .member
        .iter()
        .position(|member| member.id == commander_id)
    else {
        return Err(INVALID);
    };
    if guild.member[index].duty == 1 {
        return Err(INVALID);
    }
    guild.member.remove(index);
    guild.base.member_count = guild.member.len() as u32;
    Ok(())
}

fn guild_member_capacity(level: u32) -> usize {
    20u32
        .saturating_add(level.saturating_sub(1).saturating_mul(2))
        .min(MAX_GUILD_MEMBERS as u32) as usize
}

#[cfg(test)]
mod tests {
    use super::{GUILD_WAIT_SECONDS, MAX_GUILD_MEMBERS, guild_member_capacity, remove_member};
    use crate::proto::{GuildBaseInfo, GuildExpansionInfo, GuildInfo, MemberInfo, WeeklyTask};

    fn member(id: u32, duty: u32) -> MemberInfo {
        MemberInfo {
            liveness: 0,
            duty,
            id,
            name: format!("player{id}"),
            lv: 1,
            adv: String::new(),
            online: 0,
            pre_online_time: 0,
            display: None,
            join_time: 0,
        }
    }

    fn guild() -> GuildInfo {
        GuildInfo {
            base: GuildBaseInfo {
                id: 10,
                policy: 1,
                faction: 1,
                name: "Fleet".into(),
                level: 1,
                announce: String::new(),
                manifesto: "Welcome".into(),
                exp: 0,
                member_count: 2,
                change_faction_cd: 0,
                kick_leader_cd: 0,
            },
            member: vec![member(1, 1), member(2, 5)],
            log: Vec::new(),
            guild_ex: GuildExpansionInfo {
                capital: 0,
                this_weekly_tasks: WeeklyTask { id: 0, progress: 0 },
                benefit_finish_time: 0,
                technologys: Vec::new(),
                retreat_cnt: 0,
                tech_cancel_cnt: 0,
                last_benefit_finish_time: 0,
                active_event_cnt: 0,
            },
        }
    }

    #[test]
    fn leaving_removes_member_and_updates_count_but_keeps_commander() {
        let mut guild = guild();
        assert_eq!(remove_member(&mut guild, 2), Ok(()));
        assert_eq!(guild.base.member_count, 1);
        assert_eq!(guild.member.len(), 1);
        assert_eq!(guild.member[0].id, 1);
        assert_eq!(remove_member(&mut guild, 1), Err(1));
        assert_eq!(GUILD_WAIT_SECONDS, 86_400);
    }

    #[test]
    fn guild_capacity_matches_level_progression_and_cap() {
        assert_eq!(guild_member_capacity(1), 20);
        assert_eq!(guild_member_capacity(2), 22);
        assert_eq!(guild_member_capacity(u32::MAX), MAX_GUILD_MEMBERS);
    }
}
