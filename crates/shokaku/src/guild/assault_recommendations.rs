use crate::{
    guild::requests::RecommendedAssaultShip,
    network::router::{Commander, Ctx},
    packet::{Packet, Required},
    player::document::Membership,
    proto::{Cs61031, Cs61033, Cs61035, Cs61037, Sc61032, Sc61034, Sc61036, Sc61038, TeamCell},
};

const RESULT_OK: u32 = 0;
const RESULT_INVALID: u32 = 1;
const MAX_RECOMMENDED_SHIPS: usize = 9;

pub struct JoinEvent;
impl Packet for JoinEvent {
    const REQUEST: u16 = 61031;
    const RESPONSE: u16 = 61032;
    type Request = Cs61031;
    type Response = Sc61032;

    fn valid_payload(payload: &[u8]) -> bool {
        crate::wire::has_fields(payload, Cs61031::REQUIRED)
    }
}

pub struct RecommendShip;
impl Packet for RecommendShip {
    const REQUEST: u16 = 61033;
    const RESPONSE: u16 = 61034;
    type Request = Cs61033;
    type Response = Sc61034;

    fn valid_payload(payload: &[u8]) -> bool {
        crate::wire::has_fields(payload, Cs61033::REQUIRED)
    }
}

pub struct RefreshRecommendations;
impl Packet for RefreshRecommendations {
    const REQUEST: u16 = 61035;
    const RESPONSE: u16 = 61036;
    type Request = Cs61035;
    type Response = Sc61036;

    fn valid_payload(payload: &[u8]) -> bool {
        crate::wire::has_fields(payload, Cs61035::REQUIRED)
    }
}

pub struct ReportRank;
impl Packet for ReportRank {
    const REQUEST: u16 = 61037;
    const RESPONSE: u16 = 61038;
    type Request = Cs61037;
    type Response = Sc61038;

    fn valid_payload(payload: &[u8]) -> bool {
        crate::wire::has_fields(payload, Cs61037::REQUIRED)
    }
}

fn joined(ctx: &Ctx<'_>, commander: Commander) -> Option<bool> {
    ctx.player_state?.read(Some(commander.0), |doc| {
        matches!(doc.guild_membership, Membership::Joined)
    })
}

pub fn join_event(ctx: &Ctx<'_>, commander: Commander, request: Cs61031) -> Option<Sc61032> {
    let now = ctx.clock.unix_seconds();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        if request.r#type != 0 || !matches!(doc.guild_membership, Membership::Joined) {
            return Err(());
        }
        let state = doc.guild_requests.as_mut().ok_or(())?;
        let operation = state.active_operation(now).ok_or(())?;
        if state.joined_operation_at == Some(operation.started_at) {
            return Err(());
        }
        state.joined_operation_at = Some(operation.started_at);
        state.member_liveness = state.member_liveness.saturating_add(1);
        let logistics = doc.guild_logistics.get_or_insert_with(Default::default);
        logistics.operation_rank.record(now, &doc.region);
        Ok::<_, ()>(())
    });
    Some(Sc61032 {
        result: if result.is_some_and(|result| result.is_ok()) {
            RESULT_OK
        } else {
            RESULT_INVALID
        },
    })
}

pub fn recommend_ship(ctx: &Ctx<'_>, commander: Commander, request: Cs61033) -> Option<Sc61034> {
    let membership = joined(ctx, commander)?;
    let result = if !membership || request.recommend_uid == 0 || request.recommend_shipid == 0 {
        Err(())
    } else {
        ctx.player_state?
            .write(Some(commander.0), |doc| {
                let state = doc.guild_requests.get_or_insert_with(Default::default);
                match request.cmd {
                    0 => {
                        let found = state.recommended_assault_ships.iter().any(|entry| {
                            entry.user_id == request.recommend_uid
                                && entry.ship_id == request.recommend_shipid
                        });
                        if !found {
                            if state.recommended_assault_ships.len() >= MAX_RECOMMENDED_SHIPS {
                                return Err(());
                            }
                            state
                                .recommended_assault_ships
                                .push(RecommendedAssaultShip {
                                    user_id: request.recommend_uid,
                                    ship_id: request.recommend_shipid,
                                });
                        }
                    }
                    1 => state.recommended_assault_ships.retain(|entry| {
                        entry.user_id != request.recommend_uid
                            || entry.ship_id != request.recommend_shipid
                    }),
                    _ => return Err(()),
                }
                Ok::<_, ()>(())
            })
            .map(|result| result.map_err(|_| ()))
            .unwrap_or(Err(()))
    };
    Some(Sc61034 {
        result: if result.is_ok() {
            RESULT_OK
        } else {
            RESULT_INVALID
        },
    })
}

pub fn refresh_recommendations(
    ctx: &Ctx<'_>,
    commander: Commander,
    _request: Cs61035,
) -> Option<Sc61036> {
    let recommends = if joined(ctx, commander)? {
        ctx.player_state?.read(Some(commander.0), |doc| {
            doc.guild_requests
                .as_ref()
                .map(|state| {
                    state
                        .recommended_assault_ships
                        .iter()
                        .map(|entry| TeamCell {
                            user_id: entry.user_id,
                            ship_id: entry.ship_id,
                        })
                        .collect()
                })
                .unwrap_or_default()
        })?
    } else {
        Vec::new()
    };
    Some(Sc61036 { recommends })
}

pub fn report_rank(ctx: &Ctx<'_>, commander: Commander, request: Cs61037) -> Option<Sc61038> {
    let list = ctx.player_state?.read(Some(commander.0), |doc| {
        if !matches!(doc.guild_membership, Membership::Joined) {
            return Vec::new();
        }
        doc.guild_requests
            .as_ref()
            .and_then(|state| {
                state
                    .event_reports
                    .iter()
                    .find(|report| report.id == request.id && report.event_type == 2)
                    .map(|report| {
                        super::event_queries::rank_rows(report.rank.as_ref().or_else(|| {
                            state
                                .operation_boss_damage
                                .get(&report.operation_started_at)
                        }))
                    })
            })
            .unwrap_or_default()
    })?;
    Some(Sc61038 { list })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::guild::requests::GuildRequestState;

    #[test]
    fn recommendation_limit_and_removal_follow_client_commands() {
        let mut state = GuildRequestState::default();
        for ship_id in 1..=MAX_RECOMMENDED_SHIPS as u32 {
            state
                .recommended_assault_ships
                .push(RecommendedAssaultShip {
                    user_id: 7,
                    ship_id,
                });
        }
        assert_eq!(state.recommended_assault_ships.len(), 9);
        state
            .recommended_assault_ships
            .retain(|entry| entry.ship_id != 9);
        assert_eq!(state.recommended_assault_ships.len(), 8);
    }
}
