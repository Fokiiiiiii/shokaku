use crate::{
    inventory::ledger::{Cost, DropKind, Inventory, Ledger},
    network::router::{Commander, Ctx, Reply},
    packet::Packet,
    player::{document::Membership, store::StoreError},
    proto::{self, Cs60026, Sc60027},
};
use prost::Message;

const RENAME_COST: u64 = 100;
const FACTION_COOLDOWN: u32 = 30 * 24 * 60 * 60;
const INVALID_NAME: u32 = 2015;
const INVALID_REQUEST: u32 = 1;

pub struct ModifyGuild;

impl Packet for ModifyGuild {
    const REQUEST: u16 = 60026;
    const RESPONSE: u16 = 60027;
    type Request = Cs60026;
    type Response = Sc60027;
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, request: Cs60026) -> Option<Reply<Sc60027>> {
    let state = ctx.player_state?;
    let mut update = None;
    let result = state.write(Some(commander.0), |document| {
        if !matches!(document.guild_membership, Membership::Joined) {
            return Err(ModifyError::NoGuild);
        }
        let next_inventory = if request.r#type == 1 {
            let snapshot = ctx.snapshot.ok_or(ModifyError::InvalidRequest)?;
            let resources = snapshot.payload(11003).ok_or(ModifyError::InvalidRequest)?;
            let items = snapshot.payload(15001).ok_or(ModifyError::InvalidRequest)?;
            let inventory =
                Inventory::from_login(resources, items).ok_or(ModifyError::InvalidRequest)?;
            Some(
                inventory
                    .spend(
                        document.inventory.as_ref().unwrap_or(&Ledger::default()),
                        &[Cost {
                            kind: DropKind::Resource,
                            id: 4,
                            count: RENAME_COST,
                        }],
                    )
                    .map_err(|_| ModifyError::InvalidRequest)?,
            )
        } else {
            None
        };
        let mut saved = document
            .guild_info
            .as_deref()
            .and_then(|bytes| proto::Sc60000::decode(bytes).ok())
            .or_else(|| {
                document
                    .guild
                    .as_ref()
                    .map(super::creation::created_guild_info)
            })
            .ok_or(ModifyError::NoGuild)?;
        if saved.guild.base.id == 0
            || !saved
                .guild
                .member
                .iter()
                .any(|member| member.id == commander.0 && matches!(member.duty, 1 | 2))
        {
            return Err(ModifyError::InvalidRequest);
        }
        let guild = &mut saved.guild.base;
        let faction_change_time = ctx.clock.unix_seconds();
        let text = request.str.as_deref().unwrap_or_default();
        let value = request.int.unwrap_or_default();
        match request.r#type {
            1 => {
                if !valid_text(text, 20) {
                    return Err(ModifyError::InvalidName);
                }
                guild.name = text.to_owned();
            }
            2 => {
                let deadline = faction_change_deadline(
                    faction_change_time,
                    guild.change_faction_cd,
                    guild.faction,
                    value,
                )
                .ok_or(ModifyError::InvalidRequest)?;
                let faction = value;
                guild.faction = faction;
                guild.change_faction_cd = deadline;
            }
            3 => {
                if !matches!(value, 1 | 2) {
                    return Err(ModifyError::InvalidRequest);
                }
                guild.policy = value;
            }
            4 => {
                if !valid_text(
                    text,
                    crate::player::document::GuildState::MAX_MANIFESTO_CHARS,
                ) {
                    return Err(ModifyError::InvalidRequest);
                }
                guild.manifesto = text.to_owned();
            }
            5 => {
                if text.chars().count() > crate::player::document::GuildState::MAX_MANIFESTO_CHARS
                    || text.chars().any(char::is_control)
                {
                    return Err(ModifyError::InvalidRequest);
                }
                guild.announce = text.to_owned();
            }
            _ => return Err(ModifyError::InvalidRequest),
        }
        update = Some(guild.clone());
        if let Some(created) = &mut document.guild {
            created.name.clone_from(&guild.name);
            created.announce.clone_from(&guild.announce);
            created.manifesto.clone_from(&guild.manifesto);
            created.policy = guild.policy;
            created.faction = guild.faction;
            created.change_faction_cd = guild.change_faction_cd;
        }
        if document.guild_info.is_some() {
            document.guild_info = Some(super::guild_profile::encode_saved(
                &saved,
                document.guild_info.as_deref(),
            ));
        }
        if let Some(next_inventory) = next_inventory {
            document.inventory = Some(next_inventory);
        }
        Ok::<_, ModifyError>(())
    });
    let result = match result? {
        Ok(()) => 0,
        Err(StoreError::Rejected(ModifyError::InvalidName)) => INVALID_NAME,
        Err(StoreError::Rejected(ModifyError::NoGuild | ModifyError::InvalidRequest))
        | Err(StoreError::Persist(_)) => INVALID_REQUEST,
    };
    let mut reply = Reply::from(Sc60027 { result });
    if result == 0 {
        reply.pushes.push(crate::network::router::Push {
            packet_id: 60030,
            payload: proto::Sc60030 { guild: update? }.encode_to_vec(),
        });
    }
    Some(reply)
}

fn valid_text(value: &str, max_chars: usize) -> bool {
    let length = value.chars().count();
    (1..=max_chars).contains(&length)
        && !value.trim().is_empty()
        && !value.chars().any(char::is_control)
}

fn faction_change_deadline(now: u32, cooldown_until: u32, current: u32, next: u32) -> Option<u32> {
    (matches!(next, 1 | 2) && next != current && now >= cooldown_until)
        .then(|| now.saturating_add(FACTION_COOLDOWN))
}

enum ModifyError {
    NoGuild,
    InvalidName,
    InvalidRequest,
}

#[cfg(test)]
mod tests {
    use super::{FACTION_COOLDOWN, faction_change_deadline, valid_text};

    #[test]
    fn guild_text_uses_client_visible_bounds_and_control_filter() {
        assert!(valid_text("Fleet", 20));
        assert!(valid_text("艦隊", 20));
        assert!(!valid_text("  ", 20));
        assert!(!valid_text(&"a".repeat(21), 20));
        assert!(!valid_text("Fleet\n", 20));
    }

    #[test]
    fn faction_change_observes_cooldown_and_sets_thirty_day_deadline() {
        assert_eq!(faction_change_deadline(100, 101, 1, 2), None);
        assert_eq!(faction_change_deadline(101, 101, 1, 1), None);
        assert_eq!(
            faction_change_deadline(101, 101, 1, 2),
            Some(101 + FACTION_COOLDOWN)
        );
        assert_eq!(faction_change_deadline(101, 0, 1, 3), None);
    }
}
