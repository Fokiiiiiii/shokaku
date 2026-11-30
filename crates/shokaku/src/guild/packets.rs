use crate::{
    inventory::ledger::{Cost, DropKind, Inventory, Ledger},
    network::router::{Commander, Ctx},
    packet::Packet,
    player::{document::GuildState, store::StoreError},
    proto::{self, Cs60001, Cs60003, Sc60002, Sc60004},
};
use prost::Message;

const CREATE_GUILD_COST: u64 = 300;
pub(crate) const BASE_CAPITAL: u32 = 20_000;
const DEFAULT_TECHNOLOGY: u32 = 1_000;
const INVALID_NAME: u32 = 2015;
const INVALID_REQUEST: u32 = 1;

pub struct CreateGuild;

impl Packet for CreateGuild {
    const REQUEST: u16 = 60001;
    const RESPONSE: u16 = 60002;
    type Request = Cs60001;
    type Response = Sc60002;
}

pub struct GuildRequests;

impl Packet for GuildRequests {
    const REQUEST: u16 = 60003;
    const RESPONSE: u16 = 60004;
    type Request = Cs60003;
    type Response = Sc60004;
}

pub fn create(ctx: &Ctx<'_>, commander: Commander, request: Cs60001) -> Option<Sc60002> {
    let state = ctx.player_state?;
    let snapshot = ctx.snapshot?;
    let profile = proto::Sc11003::decode(snapshot.payload(11003)?).ok()?;
    let inventory = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    let empty_ledger = Ledger::default();
    let result = state.write(Some(commander.0), |document| {
        if document.guild.is_some()
            || !matches!(
                document.guild_membership,
                crate::player::document::Membership::NotJoined
            )
        {
            return Err(CreateError::AlreadyJoined);
        }
        if !valid_name(&request.name) {
            return Err(CreateError::InvalidName);
        }
        if !valid_manifesto(&request.manifesto)
            || !matches!(request.faction, 1 | 2)
            || !matches!(request.policy, 1 | 2)
        {
            return Err(CreateError::InvalidRequest);
        }
        let next_ledger = inventory
            .spend(
                document.inventory.as_ref().unwrap_or(&empty_ledger),
                &[Cost {
                    kind: DropKind::Resource,
                    id: 4,
                    count: CREATE_GUILD_COST,
                }],
            )
            .map_err(|_| CreateError::Inventory)?;
        let id = commander.0;
        if id == 0 || profile.id != id {
            return Err(CreateError::InvalidRequest);
        }
        document.inventory = Some(next_ledger);
        document.guild = Some(GuildState {
            id,
            faction: request.faction,
            policy: request.policy,
            name: request.name.clone(),
            manifesto: request.manifesto.clone(),
            announce: String::new(),
            change_faction_cd: 0,
            created_at: ctx.clock.unix_seconds(),
            commander_name: profile.name.clone(),
            commander_level: profile.level,
            commander_adv: profile.adv.clone(),
            chat: Vec::new(),
        });
        document.guild_membership = crate::player::document::Membership::Joined;
        Ok(id)
    });
    let (result, id) = match result? {
        Ok(id) => (0, id),
        Err(StoreError::Rejected(CreateError::InvalidName)) => (INVALID_NAME, 0),
        Err(StoreError::Rejected(CreateError::AlreadyJoined | CreateError::InvalidRequest)) => {
            (INVALID_REQUEST, 0)
        }
        Err(StoreError::Rejected(CreateError::Inventory)) | Err(StoreError::Persist(_)) => {
            (INVALID_REQUEST, 0)
        }
    };
    Some(Sc60002 { result, id })
}

pub fn requests(ctx: &Ctx<'_>, commander: Commander, request: Cs60003) -> Option<Sc60004> {
    if request.id == 0 {
        return None;
    }
    let request_list = ctx
        .player_state
        .and_then(|state| {
            state.read(Some(commander.0), |doc| {
                if guild_id(doc) != Some(request.id) {
                    return Vec::new();
                }
                doc.guild_incoming
                    .get(&request.id)
                    .into_iter()
                    .flat_map(|incoming| incoming.iter())
                    .filter_map(|(id, bytes)| {
                        proto::MsgInfo::decode(bytes.as_slice())
                            .ok()
                            .filter(|msg| msg.player.id == *id)
                    })
                    .collect()
            })
        })
        .unwrap_or_default();
    Some(Sc60004 { request_list })
}

pub(crate) fn profile_display(
    snapshot: Option<&crate::login::snapshot::Snapshot>,
) -> Option<proto::Displayinfo> {
    let snapshot = snapshot?;
    let profile = proto::Sc11003::decode(snapshot.payload(11003)?).ok()?;
    profile
        .display
        .filter(|display| display.icon != 0)
        .or_else(|| {
            let ships = proto::Sc12001::decode(snapshot.payload(12001)?).ok()?;
            let ship = ships
                .shiplist
                .into_iter()
                .find(|ship| ship.template_id != 0)?;
            Some(proto::Displayinfo {
                icon: ship.template_id,
                ..Default::default()
            })
        })
}

pub(crate) fn guild_id(doc: &crate::player::document::PlayerDocument) -> Option<u32> {
    if !matches!(
        doc.guild_membership,
        crate::player::document::Membership::Joined
    ) {
        return None;
    }
    doc.guild.as_ref().map(|guild| guild.id).or_else(|| {
        let info = proto::Sc60000::decode(doc.guild_info.as_deref()?).ok()?;
        (info.guild.base.id != 0).then_some(info.guild.base.id)
    })
}

pub(crate) fn encode_saved(info: &proto::Sc60000, original: Option<&[u8]>) -> Vec<u8> {
    use crate::wire::WireMessage;
    let encoded = info.encode_to_vec();
    let expansion = original
        .and_then(WireMessage::parse)
        .and_then(|wire| WireMessage::parse(wire.length_delimited(1)?))
        .and_then(|guild| guild.length_delimited(4).map(<[u8]>::to_vec));
    if let Some(expansion) = expansion
        && let Some(mut wire) = WireMessage::parse(&encoded)
        && let Some(mut guild) = wire.length_delimited(1).and_then(WireMessage::parse)
    {
        guild.set_length_delimited(4, expansion);
        wire.set_length_delimited(1, guild.encode());
        return wire.encode();
    }
    encoded
}

pub(crate) fn member_liveness(doc: &crate::player::document::PlayerDocument) -> u32 {
    let base = doc
        .guild_info
        .as_deref()
        .and_then(|bytes| {
            proto::Sc60000::decode(bytes)
                .ok()?
                .guild
                .member
                .into_iter()
                .find(|member| member.id == doc.commander_id)
                .map(|member| member.liveness)
        })
        .unwrap_or_default();
    base.saturating_add(
        doc.guild_logistics
            .as_ref()
            .map_or(0, |logistics| logistics.liveness),
    )
    .saturating_add(
        doc.guild_requests
            .as_ref()
            .map_or(0, |requests| requests.member_liveness),
    )
}

pub(crate) fn commander_name(
    ctx: &Ctx<'_>,
    doc: &crate::player::document::PlayerDocument,
) -> String {
    doc.commander
        .as_ref()
        .and_then(|state| state.name.clone())
        .or_else(|| {
            ctx.snapshot.and_then(|snapshot| {
                let profile = proto::Sc11003::decode(snapshot.payload(11003)?).ok()?;
                (profile.id == doc.commander_id).then_some(profile.name)
            })
        })
        .or_else(|| doc.guild.as_ref().map(|guild| guild.commander_name.clone()))
        .or_else(|| {
            doc.guild_info.as_deref().and_then(|bytes| {
                proto::Sc60000::decode(bytes)
                    .ok()?
                    .guild
                    .member
                    .into_iter()
                    .find(|member| member.id == doc.commander_id)
                    .map(|member| member.name)
            })
        })
        .unwrap_or_default()
}

fn valid_name(value: &str) -> bool {
    let length = value.chars().count();
    (1..=20).contains(&length) && !value.trim().is_empty() && !value.chars().any(char::is_control)
}

fn valid_manifesto(value: &str) -> bool {
    let length = value.chars().count();
    (1..=GuildState::MAX_MANIFESTO_CHARS).contains(&length)
        && !value.trim().is_empty()
        && !value.chars().any(char::is_control)
}

enum CreateError {
    AlreadyJoined,
    InvalidName,
    InvalidRequest,
    Inventory,
}

pub fn created_guild_info(state: &GuildState) -> proto::Sc60000 {
    proto::Sc60000 {
        guild: proto::GuildInfo {
            base: proto::GuildBaseInfo {
                id: state.id,
                policy: state.policy,
                faction: state.faction,
                name: state.name.clone(),
                level: 1,
                announce: state.announce.clone(),
                manifesto: state.manifesto.clone(),
                exp: 0,
                member_count: 1,
                change_faction_cd: state.change_faction_cd,
                kick_leader_cd: 0,
            },
            member: vec![proto::MemberInfo {
                liveness: 0,
                duty: 1,
                id: state.id,
                name: state.commander_name.clone(),
                lv: state.commander_level,
                adv: state.commander_adv.clone(),
                online: 1,
                pre_online_time: 0,
                display: None,
                join_time: state.created_at,
            }],
            log: Vec::new(),
            guild_ex: proto::GuildExpansionInfo {
                capital: BASE_CAPITAL,
                this_weekly_tasks: proto::WeeklyTask { id: 0, progress: 0 },
                benefit_finish_time: 0,
                technologys: vec![proto::GuildTechnology {
                    id: DEFAULT_TECHNOLOGY,
                    state: 1,
                    progress: 0,
                }],
                retreat_cnt: 0,
                tech_cancel_cnt: 0,
                last_benefit_finish_time: 0,
                active_event_cnt: 0,
            },
        },
    }
}

#[cfg(test)]
mod tests {
    use super::{created_guild_info, requests, valid_manifesto, valid_name};
    use crate::network::router::{Commander, Ctx, FixedClock};
    use crate::player::document::GuildState;

    #[test]
    fn creation_input_matches_client_name_bounds_and_requires_a_manifesto() {
        assert!(valid_name("Fleet"));
        assert!(valid_name("艦隊"));
        assert!(!valid_name("  "));
        assert!(!valid_name(&"a".repeat(21)));
        assert!(valid_manifesto("Ready"));
        assert!(!valid_manifesto("\n"));
    }

    #[test]
    fn created_guild_starts_with_client_visible_base_values() {
        let guild = GuildState {
            id: 31,
            faction: 1,
            policy: 2,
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
        let info = created_guild_info(&guild);
        assert_eq!(info.guild.base.member_count, 1);
        assert_eq!(info.guild.base.name, "Fleet");
        assert_eq!(info.guild.guild_ex.capital, 20_000);
        assert_eq!(info.guild.guild_ex.technologys[0].id, 1_000);
    }

    #[test]
    fn guild_request_lookup_returns_the_empty_list_for_a_valid_guild() {
        let clock = FixedClock(0);
        let ctx = Ctx {
            player_state: None,
            grant: None,
            snapshot: None,
            gamedata: None,
            clock: &clock,
        };
        let response = requests(&ctx, Commander(1), crate::proto::Cs60003 { id: 1 }).unwrap();
        assert!(response.request_list.is_empty());
        assert!(requests(&ctx, Commander(1), crate::proto::Cs60003 { id: 0 }).is_none());
    }
}
