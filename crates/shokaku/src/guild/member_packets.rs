use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    player::{document::Membership, store::StoreError},
    proto::{self, Cs60005, Cs60012, Cs60014, Cs60016, Sc60006, Sc60013, Sc60015, Sc60017},
};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const INVALID: u32 = 1;
const JOIN_COOLDOWN: u32 = 4;
const APPLICATIONS_FULL: u32 = 6;
const MAX_APPLICATIONS: usize = 50;
const MAX_APPLICATION_TEXT: usize = 200;
const MAX_GUILD_MEMBERS: usize = 40;
const MAX_DEPUTIES: usize = 4;
const IMPEACH_OFFLINE_SECONDS: u32 = 10 * 24 * 60 * 60;
const IMPEACH_DELAY_SECONDS: u32 = 24 * 60 * 60;

pub struct Apply;
impl Packet for Apply {
    const REQUEST: u16 = 60005;
    const RESPONSE: u16 = 60006;
    type Request = Cs60005;
    type Response = Sc60006;
}

pub struct SetDuty;
impl Packet for SetDuty {
    const REQUEST: u16 = 60012;
    const RESPONSE: u16 = 60013;
    type Request = Cs60012;
    type Response = Sc60013;
}

pub struct Fire;
impl Packet for Fire {
    const REQUEST: u16 = 60014;
    const RESPONSE: u16 = 60015;
    type Request = Cs60014;
    type Response = Sc60015;
}

pub struct Impeach;
impl Packet for Impeach {
    const REQUEST: u16 = 60016;
    const RESPONSE: u16 = 60017;
    type Request = Cs60016;
    type Response = Sc60017;
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuildMemberActions {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub applications: BTreeMap<u32, GuildApplication>,
}

impl GuildMemberActions {
    pub fn valid(&self) -> bool {
        self.applications.len() <= MAX_APPLICATIONS
            && self.applications.iter().all(|(guild_id, application)| {
                *guild_id != 0
                    && application.guild_id == *guild_id
                    && application.content.chars().count() <= MAX_APPLICATION_TEXT
                    && !application.content.chars().any(char::is_control)
            })
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuildApplication {
    pub guild_id: u32,
    pub content: String,
    pub applied_at: u32,
}

pub fn apply(ctx: &Ctx<'_>, commander: Commander, request: Cs60005) -> Option<Sc60006> {
    let state = ctx.player_state?;
    let now = ctx.clock.unix_seconds();
    let result = state.write(Some(commander.0), |document| {
        if document.commander_id != commander.0
            || request.id == 0
            || matches!(document.guild_membership, Membership::Joined)
            || request.content.chars().count() > MAX_APPLICATION_TEXT
            || request.content.chars().any(char::is_control)
        {
            return Err(INVALID);
        }
        if now < document.guild_wait_until.unwrap_or_default() {
            return Err(JOIN_COOLDOWN);
        }
        let actions = document
            .guild_member_actions
            .get_or_insert_with(Default::default);
        if !actions.applications.contains_key(&request.id)
            && actions.applications.len() >= MAX_APPLICATIONS
        {
            return Err(APPLICATIONS_FULL);
        }
        if let Some(profile) = ctx
            .snapshot
            .and_then(|snapshot| proto::Sc11003::decode(snapshot.payload(11003)?).ok())
            && profile.id == commander.0
        {
            let message = proto::MsgInfo {
                timestamp: now,
                player: proto::PlayerInfo {
                    id: profile.id,
                    name: document
                        .commander
                        .as_ref()
                        .and_then(|c| c.name.clone())
                        .unwrap_or(profile.name),
                    lv: document
                        .gm
                        .as_ref()
                        .and_then(|gm| gm.commander_level)
                        .unwrap_or(profile.level),
                    display: profile.display,
                },
                content: request.content.clone(),
            };
            document
                .guild_incoming
                .entry(request.id)
                .or_default()
                .insert(commander.0, message.encode_to_vec());
        }
        actions.applications.insert(
            request.id,
            GuildApplication {
                guild_id: request.id,
                content: request.content,
                applied_at: now,
            },
        );
        Ok(())
    });
    Some(Sc60006 {
        result: match result? {
            Ok(()) => 0,
            Err(StoreError::Rejected(code)) => code,
            Err(StoreError::Persist(_)) => INVALID,
        },
    })
}

pub fn set_duty(ctx: &Ctx<'_>, commander: Commander, request: Cs60012) -> Option<Sc60013> {
    let result = mutate_guild(ctx, commander, |guild, _| {
        let Some(self_index) = guild
            .member
            .iter()
            .position(|member| member.id == commander.0)
        else {
            return Err(INVALID);
        };
        let self_duty = guild.member[self_index].duty;
        if !matches!(self_duty, 1 | 2) {
            return Err(INVALID);
        }
        let Some(target_index) = guild.member.iter().position(|member| {
            member.id == request.player_id
                && member.id != commander.0
                && member.duty > self_duty
                && member.duty != 5
                && member.duty != request.duty_id
        }) else {
            return Err(INVALID);
        };
        let target_duty = guild.member[target_index].duty;
        match request.duty_id {
            1 if self_duty == 1 && target_duty == 2 => {
                guild.member[self_index].duty = 4;
            }
            2 if self_duty == 1 => {
                if guild
                    .member
                    .iter()
                    .filter(|member| member.duty == 2)
                    .count()
                    >= MAX_DEPUTIES
                {
                    return Err(INVALID);
                }
            }
            3 | 4 => {}
            _ => return Err(INVALID),
        }
        guild.member[target_index].duty = request.duty_id;
        if request.duty_id == 1 && guild.base.kick_leader_cd != 0 {
            guild.base.kick_leader_cd = 0;
        }
        Ok(())
    });
    Some(Sc60013 { result })
}

pub fn fire(ctx: &Ctx<'_>, commander: Commander, request: Cs60014) -> Option<Sc60015> {
    let result = mutate_guild(ctx, commander, |guild, _| {
        let self_duty = guild
            .member
            .iter()
            .find(|member| member.id == commander.0)
            .map(|member| member.duty)
            .ok_or(INVALID)?;
        if !matches!(self_duty, 1 | 2) {
            return Err(INVALID);
        }
        let Some(target_index) = guild.member.iter().position(|member| {
            member.id == request.player_id && member.id != commander.0 && member.duty > self_duty
        }) else {
            return Err(INVALID);
        };
        guild.member.remove(target_index);
        guild.base.member_count = guild.member.len() as u32;
        Ok(())
    });
    Some(Sc60015 { result })
}

pub fn impeach(ctx: &Ctx<'_>, commander: Commander, request: Cs60016) -> Option<Sc60017> {
    let result = mutate_guild(ctx, commander, |guild, now| {
        let self_duty = guild
            .member
            .iter()
            .find(|member| member.id == commander.0)
            .map(|member| member.duty)
            .ok_or(INVALID)?;
        let Some(leader) = guild
            .member
            .iter()
            .find(|member| member.id == request.player_id && member.duty == 1)
        else {
            return Err(INVALID);
        };
        if self_duty != 2
            || guild.base.kick_leader_cd > now
            || leader.online != 0
            || now.saturating_sub(leader.pre_online_time) <= IMPEACH_OFFLINE_SECONDS
        {
            return Err(INVALID);
        }
        guild.base.kick_leader_cd = now.saturating_add(IMPEACH_DELAY_SECONDS);
        Ok(())
    });
    Some(Sc60017 { result })
}

pub(crate) fn settle_impeachment(doc: &mut crate::player::document::PlayerDocument, now: u32) {
    let Some(mut info) = doc
        .guild_info
        .as_deref()
        .and_then(|bytes| proto::Sc60000::decode(bytes).ok())
    else {
        return;
    };
    let guild = &mut info.guild;
    if guild.base.kick_leader_cd == 0 || guild.base.kick_leader_cd > now {
        return;
    }
    let successor = guild
        .member
        .iter()
        .position(|member| member.duty == 2 && Some(member.id) == doc.guild_impeacher)
        .or_else(|| guild.member.iter().position(|member| member.duty == 2));
    if let Some(successor) = successor {
        if let Some(leader) = guild.member.iter_mut().find(|member| member.duty == 1) {
            leader.duty = 2;
        }
        guild.member[successor].duty = 1;
    }
    guild.base.kick_leader_cd = 0;
    doc.guild_impeacher = None;
    doc.guild_info = Some(super::guild_profile::encode_saved(
        &info,
        doc.guild_info.as_deref(),
    ));
}

fn mutate_guild(
    ctx: &Ctx<'_>,
    commander: Commander,
    mutate: impl FnOnce(&mut proto::GuildInfo, u32) -> Result<(), u32>,
) -> u32 {
    let Some(state) = ctx.player_state else {
        return INVALID;
    };
    let now = ctx.clock.unix_seconds();
    match state.write(Some(commander.0), |document| {
        if document.commander_id != commander.0
            || !matches!(document.guild_membership, Membership::Joined)
        {
            return Err(INVALID);
        }
        let Some(bytes) = document.guild_info.as_deref() else {
            return Err(INVALID);
        };
        let mut envelope = proto::Sc60000::decode(bytes).map_err(|_| INVALID)?;
        if envelope.guild.base.id == 0 || envelope.guild.member.len() > MAX_GUILD_MEMBERS {
            return Err(INVALID);
        }
        let previous_deadline = envelope.guild.base.kick_leader_cd;
        mutate(&mut envelope.guild, now)?;
        if envelope.guild.base.kick_leader_cd > previous_deadline {
            document.guild_impeacher = Some(commander.0);
        }
        document.guild_info = Some(super::guild_profile::encode_saved(
            &envelope,
            document.guild_info.as_deref(),
        ));
        Ok(())
    }) {
        Some(Ok(())) => 0,
        Some(Err(StoreError::Rejected(code))) => code,
        Some(Err(StoreError::Persist(_))) | None => INVALID,
    }
}

#[cfg(test)]
mod tests {
    use super::{GuildApplication, GuildMemberActions, MAX_APPLICATION_TEXT};
    use std::collections::BTreeMap;

    #[test]
    fn persisted_applications_replace_by_guild_and_keep_client_text_bounds() {
        let mut actions = GuildMemberActions {
            applications: BTreeMap::from([(
                7,
                GuildApplication {
                    guild_id: 7,
                    content: "hello".into(),
                    applied_at: 10,
                },
            )]),
        };
        assert!(actions.valid());
        actions.applications.get_mut(&7).unwrap().content = "x".repeat(MAX_APPLICATION_TEXT + 1);
        assert!(!actions.valid());
    }
}
