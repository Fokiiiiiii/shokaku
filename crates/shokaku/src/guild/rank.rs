use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    player::document::Membership,
    proto::{Cs62029, RankInfo, Sc62030},
};

const RANK_PERIODS: [u32; 3] = [1, 2, 3];

pub struct GuildRank;

impl Packet for GuildRank {
    const REQUEST: u16 = 62029;
    const RESPONSE: u16 = 62030;
    type Request = Cs62029;
    type Response = Sc62030;
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, request: Cs62029) -> Option<Sc62030> {
    let state = ctx.player_state?;
    let is_member = state.read(Some(commander.0), |document| {
        document.commander_id == commander.0
            && matches!(document.guild_membership, Membership::Joined)
            && document.guild.as_ref().is_some_and(|guild| guild.id > 0)
    });
    Some(response(is_member.unwrap_or(false), request.r#type))
}

fn response(is_member: bool, rank_type: u32) -> Sc62030 {
    let list = if is_member && matches!(rank_type, 1..=3) {
        RANK_PERIODS
            .into_iter()
            .map(|period| RankInfo {
                period,
                rankuserinfo: Vec::new(),
            })
            .collect()
    } else {
        Vec::new()
    };
    Sc62030 { list }
}

#[cfg(test)]
mod tests {
    use super::{RANK_PERIODS, RankInfo, response};
    use prost::Message;

    #[test]
    fn guild_rank_returns_client_period_rows_for_members() {
        let response = response(true, 1);
        assert_eq!(
            response
                .list
                .iter()
                .map(|row| row.period)
                .collect::<Vec<_>>(),
            RANK_PERIODS
        );
        assert!(response.list.iter().all(|row| row.rankuserinfo.is_empty()));
    }

    #[test]
    fn guild_rank_returns_empty_for_nonmembers_and_unknown_tabs() {
        assert!(response(false, 1).list.is_empty());
        assert!(response(true, 4).list.is_empty());
    }

    #[test]
    fn guild_rank_wire_rows_match_the_client_descriptor() {
        let response = crate::proto::Sc62030 {
            list: vec![RankInfo {
                period: 1,
                rankuserinfo: vec![crate::proto::RankUserInfo {
                    user_id: 17,
                    count: 0,
                }],
            }],
        };
        let decoded = crate::proto::Sc62030::decode(response.encode_to_vec().as_slice()).unwrap();
        assert_eq!(decoded.list[0].rankuserinfo[0].user_id, 17);
    }
}
