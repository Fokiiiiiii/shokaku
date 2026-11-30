use prost::Message;

#[derive(Clone, PartialEq, Message)]
pub struct Sc60000 {
    #[prost(message, required, tag = "1")]
    pub guild: GuildInfo,
}
#[derive(Clone, PartialEq, Message)]
pub struct GuildInfo {
    #[prost(message, required, tag = "1")]
    pub base: GuildBaseInfo,
    #[prost(message, required, tag = "4")]
    pub guild_ex: GuildExpansionInfo,
}
#[derive(Clone, PartialEq, Message)]
pub struct GuildBaseInfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub policy: u32,
    #[prost(uint32, required, tag = "3")]
    pub faction: u32,
    #[prost(string, required, tag = "4")]
    pub name: String,
    #[prost(uint32, required, tag = "5")]
    pub level: u32,
    #[prost(string, required, tag = "6")]
    pub announce: String,
    #[prost(string, required, tag = "7")]
    pub manifesto: String,
    #[prost(uint32, required, tag = "8")]
    pub exp: u32,
    #[prost(uint32, required, tag = "9")]
    pub member_count: u32,
    #[prost(uint32, required, tag = "10")]
    pub change_faction_cd: u32,
    #[prost(uint32, required, tag = "11")]
    pub kick_leader_cd: u32,
}
#[derive(Clone, PartialEq, Message)]
pub struct GuildExpansionInfo {
    #[prost(uint32, required, tag = "1")]
    pub capital: u32,
    #[prost(message, required, tag = "2")]
    pub this_weekly_tasks: WeeklyTask,
    #[prost(uint32, required, tag = "3")]
    pub benefit_finish_time: u32,
    #[prost(uint32, required, tag = "5")]
    pub retreat_cnt: u32,
    #[prost(uint32, required, tag = "6")]
    pub tech_cancel_cnt: u32,
    #[prost(uint32, required, tag = "7")]
    pub last_benefit_finish_time: u32,
    #[prost(uint32, required, tag = "8")]
    pub active_event_cnt: u32,
}
#[derive(Clone, PartialEq, Message)]
pub struct WeeklyTask {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub progress: u32,
    #[prost(uint32, required, tag = "3")]
    pub monday_0clock: u32,
}
#[derive(Clone, PartialEq, Message)]
struct Request {
    #[prost(uint32, optional, tag = "1")]
    kind: Option<u32>,
}
pub fn handle(
    frame: &crate::protocol::Frame,
    authentication: CommanderAuthentication,
    membership: GuildMembership,
    info: Option<&[u8]>,
) -> Option<crate::protocol::Frame> {
    if frame.marker != 0 || frame.packet_id != 60037 {
        return None;
    }
    if Request::decode(frame.payload.as_slice()).ok()?.kind? != 0 {
        return None;
    }
    let payload = if authentication == CommanderAuthentication::Authenticated
        && membership == GuildMembership::Joined
        && info.is_some_and(valid_info)
    {
        info?.to_vec()
    } else {
        response(authentication, membership)?.encode_to_vec()
    };
    Some(crate::protocol::Frame {
        marker: 0,
        packet_id: 60000,
        packet_index: frame.packet_index,
        payload,
    })
}

pub fn handle_created(
    frame: &crate::protocol::Frame,
    state: &crate::player::document::GuildState,
    weekly: Option<&crate::guild::weekly_technology::GuildWeeklyTechnologyState>,
    logistics: Option<&crate::guild::logistics::GuildLogisticsState>,
    operations: Option<(&crate::guild::requests::GuildRequestState, u32)>,
    now: u32,
) -> Option<crate::protocol::Frame> {
    if frame.marker != 0 || frame.packet_id != 60037 {
        return None;
    }
    if Request::decode(frame.payload.as_slice()).ok()?.kind? != 0 {
        return None;
    }
    let mut response = crate::guild::creation::created_guild_info(state);
    if let Some((state, _)) = operations {
        response.guild.member[0].liveness = state.member_liveness;
        response.guild.guild_ex.active_event_cnt = state
            .operations
            .as_ref()
            .map_or(0, |operation| operation.active_event_count);
    }
    let expansion = &mut response.guild.guild_ex;
    if let Some(logistics) = logistics {
        expansion.capital = logistics.capital();
        expansion.benefit_finish_time = logistics.benefit_finish_time;
        expansion.last_benefit_finish_time = logistics.last_benefit_finish_time;
    }
    if let Some(weekly) = weekly {
        expansion.technologys = weekly.technologies();
        if weekly.technology_change_day == crate::guild::logistics::server_day(now) {
            expansion.tech_cancel_cnt = weekly.technology_changes_today;
        }
    }
    let task = weekly.filter(|weekly| weekly.active_task(now)).map_or_else(
        WeeklyTask::default,
        |weekly| WeeklyTask {
            id: weekly.weekly_task_id,
            progress: u32::from(weekly.weekly_task_claimed),
            monday_0clock: weekly.weekly_task_monday_0clock,
        },
    );
    let mut wire_expansion = crate::wire::WireMessage::parse(&expansion.encode_to_vec())?;
    wire_expansion.set_length_delimited(2, task.encode_to_vec());
    let mut wire_guild = crate::wire::WireMessage::parse(&response.guild.encode_to_vec())?;
    wire_guild.set_length_delimited(4, wire_expansion.encode());
    let mut wire = crate::wire::WireMessage::default();
    wire.set_length_delimited(1, wire_guild.encode());
    Some(crate::protocol::Frame {
        marker: 0,
        packet_id: 60000,
        packet_index: frame.packet_index,
        payload: wire.encode(),
    })
}

pub(crate) fn project_saved_guild(
    mut response: crate::protocol::Frame,
    logistics: Option<&crate::guild::logistics::GuildLogisticsState>,
    operations: Option<(&crate::guild::requests::GuildRequestState, u32)>,
    weekly: Option<&crate::guild::weekly_technology::GuildWeeklyTechnologyState>,
    now: u32,
) -> Option<crate::protocol::Frame> {
    if logistics.is_none() && weekly.is_none() && operations.is_none() {
        return Some(response);
    }
    let mut wire = crate::wire::WireMessage::parse(&response.payload)?;
    let mut guild = crate::wire::WireMessage::parse(wire.length_delimited(1)?)?;
    if guild
        .length_delimited(1)
        .and_then(crate::wire::WireMessage::parse)
        .and_then(|base| base.last_varint(1))
        .unwrap_or(0)
        == 0
    {
        return Some(response);
    }
    let mut expansion = crate::wire::WireMessage::parse(guild.length_delimited(4)?)?;
    if let Some(logistics) = logistics {
        expansion.set_varint(1, u64::from(logistics.capital()));
        expansion.set_varint(3, u64::from(logistics.benefit_finish_time));
        expansion.set_varint(7, u64::from(logistics.last_benefit_finish_time));
    }
    if let Some(weekly) = weekly {
        let task = if weekly.active_task(now) {
            WeeklyTask {
                id: weekly.weekly_task_id,
                progress: u32::from(weekly.weekly_task_claimed),
                monday_0clock: weekly.weekly_task_monday_0clock,
            }
        } else {
            WeeklyTask::default()
        };
        expansion.set_length_delimited(2, task.encode_to_vec());
        expansion.remove(4);
        for tech in weekly.technologies() {
            expansion.fields.push(crate::wire::WireField {
                tag: 4,
                value: crate::wire::WireValue::LengthDelimited(tech.encode_to_vec()),
            });
        }
        let changes = if weekly.technology_change_day == crate::guild::logistics::server_day(now) {
            weekly.technology_changes_today
        } else {
            0
        };
        expansion.set_varint(6, u64::from(changes));
    }
    if let Some((state, commander)) = operations {
        if let Some(operation) = &state.operations {
            let count = expansion.last_varint(8).unwrap_or_default();
            expansion.set_varint(
                8,
                count
                    .saturating_add(u64::from(operation.active_event_count))
                    .min(u64::from(u32::MAX)),
            );
        }
        for field in guild.fields.iter_mut().filter(|field| field.tag == 2) {
            if let crate::wire::WireValue::LengthDelimited(bytes) = &mut field.value
                && let Some(mut member) = crate::wire::WireMessage::parse(bytes)
                && member.last_varint(3) == Some(u64::from(commander))
            {
                let value = member.last_varint(1).unwrap_or_default();
                member.set_varint(
                    1,
                    value
                        .saturating_add(u64::from(state.member_liveness))
                        .min(u64::from(u32::MAX)),
                );
                *bytes = member.encode();
            }
        }
    }
    guild.set_length_delimited(4, expansion.encode());
    wire.set_length_delimited(1, guild.encode());
    response.payload = wire.encode();
    Some(response)
}

pub(crate) fn project_member(
    mut frame: crate::protocol::Frame,
    commander: u32,
    display: Option<&crate::proto::Displayinfo>,
    added_liveness: u32,
) -> Option<crate::protocol::Frame> {
    use crate::wire::{WireMessage, WireValue};
    if display.is_none() && added_liveness == 0 {
        return Some(frame);
    }
    let mut wire = WireMessage::parse(&frame.payload)?;
    let mut guild = wire.length_delimited(1).and_then(WireMessage::parse)?;
    for field in guild.fields.iter_mut().filter(|field| field.tag == 2) {
        let WireValue::LengthDelimited(bytes) = &mut field.value else {
            continue;
        };
        let Some(mut member) = WireMessage::parse(bytes) else {
            continue;
        };
        if member.last_varint(3) != Some(u64::from(commander)) {
            continue;
        }
        let previous = member.last_varint(1).unwrap_or_default();
        member.set_varint(
            1,
            previous
                .saturating_add(u64::from(added_liveness))
                .min(u64::from(u32::MAX)),
        );
        if let Some(display) = display {
            member.set_length_delimited(9, display.encode_to_vec());
        }
        *bytes = member.encode();
    }
    wire.set_length_delimited(1, guild.encode());
    frame.payload = wire.encode();
    Some(frame)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommanderAuthentication {
    Unauthenticated,
    Authenticated,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuildMembership {
    NotJoined,
    Joined,
    Unknown,
}

pub fn response(
    authentication: CommanderAuthentication,
    membership: GuildMembership,
) -> Option<Sc60000> {
    if authentication != CommanderAuthentication::Authenticated {
        return None;
    }

    let _ = membership;
    Some(Sc60000 {
        guild: GuildInfo {
            base: GuildBaseInfo {
                id: 0,
                policy: 1,
                faction: 1,
                name: String::new(),
                level: 1,
                announce: String::new(),
                manifesto: String::new(),
                exp: 0,
                member_count: 0,
                change_faction_cd: 0,
                kick_leader_cd: 0,
            },
            guild_ex: GuildExpansionInfo {
                capital: 0,
                this_weekly_tasks: WeeklyTask {
                    id: 0,
                    progress: 0,
                    monday_0clock: 0,
                },
                benefit_finish_time: 0,
                retreat_cnt: 0,
                tech_cancel_cnt: 0,
                last_benefit_finish_time: 0,
                active_event_cnt: 0,
            },
        },
    })
}

pub fn valid_info(bytes: &[u8]) -> bool {
    bytes.len() <= 65_536 && Sc60000::decode(bytes).is_ok_and(|info| info.guild.base.id != 0)
}

#[cfg(test)]
mod tests {
    use super::{CommanderAuthentication, GuildMembership, handle, handle_created, response};

    #[test]
    fn guild_info_rejects_request_types_the_client_does_not_send() {
        let frame = crate::protocol::Frame {
            marker: 0,
            packet_id: 60037,
            packet_index: 7,
            payload: vec![8, 1],
        };
        assert!(
            handle(
                &frame,
                CommanderAuthentication::Authenticated,
                GuildMembership::NotJoined,
                None,
            )
            .is_none()
        );

        let guild = crate::player::document::GuildState {
            id: 1,
            faction: 1,
            policy: 1,
            name: "Fleet".into(),
            manifesto: "Ready".into(),
            announce: String::new(),
            change_faction_cd: 0,
            created_at: 1,
            commander_name: "Admiral".into(),
            commander_level: 1,
            commander_adv: String::new(),
            chat: Vec::new(),
        };
        assert!(handle_created(&frame, &guild, None, None, None, 0).is_none());
    }

    #[test]
    fn authenticated_nonmember_gets_explicit_zero_id_guild_response() {
        let response = response(
            CommanderAuthentication::Authenticated,
            GuildMembership::NotJoined,
        )
        .unwrap();

        assert_eq!(response.guild.base.id, 0);
        assert_eq!(response.guild.base.member_count, 0);
        assert_eq!(response.guild.guild_ex.this_weekly_tasks.id, 0);
    }

    #[test]
    fn legacy_membership_receives_a_response() {
        for membership in [GuildMembership::Joined, GuildMembership::Unknown] {
            assert_eq!(
                response(CommanderAuthentication::Authenticated, membership)
                    .unwrap()
                    .guild
                    .base
                    .id,
                0
            );
        }
        assert!(
            response(
                CommanderAuthentication::Unauthenticated,
                GuildMembership::NotJoined,
            )
            .is_none()
        );
    }

    #[test]
    fn saved_guild_response_is_preserved() {
        use prost::Message;
        let mut info = response(
            CommanderAuthentication::Authenticated,
            GuildMembership::NotJoined,
        )
        .unwrap();
        info.guild.base.id = 42;
        info.guild.base.name = "Fleet".into();
        let mut payload = info.encode_to_vec();
        payload.extend_from_slice(&[0x10, 0x07]);
        let frame = crate::network::testkit::payload_frame(60037, 17, vec![8, 0]);
        let result = super::handle(
            &frame,
            CommanderAuthentication::Authenticated,
            GuildMembership::Joined,
            Some(&payload),
        )
        .unwrap();
        assert_eq!(result.packet_index, 17);
        assert_eq!(result.payload, payload);
        assert!(!super::valid_info(&[0xff]));
    }
}
