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
) -> Option<crate::protocol::Frame> {
    if frame.marker != 0 || frame.packet_id != 60037 {
        return None;
    }
    Request::decode(frame.payload.as_slice()).ok()?.kind?;
    let payload = response(authentication, membership)?.encode_to_vec();
    Some(crate::protocol::Frame {
        marker: 0,
        packet_id: 60000,
        packet_index: frame.packet_index,
        payload,
    })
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
    if authentication != CommanderAuthentication::Authenticated
        || membership != GuildMembership::NotJoined
    {
        return None;
    }

    Some(Sc60000 {
        guild: GuildInfo {
            base: GuildBaseInfo {
                id: 0,
                policy: 0,
                faction: 0,
                name: String::new(),
                level: 0,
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

#[cfg(test)]
mod tests {
    use super::{CommanderAuthentication, GuildMembership, response};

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
    fn other_authentication_and_membership_states_get_no_response() {
        for (authentication, membership) in [
            (
                CommanderAuthentication::Unauthenticated,
                GuildMembership::NotJoined,
            ),
            (
                CommanderAuthentication::Authenticated,
                GuildMembership::Joined,
            ),
            (
                CommanderAuthentication::Authenticated,
                GuildMembership::Unknown,
            ),
        ] {
            assert!(response(authentication, membership).is_none());
        }
    }
}
