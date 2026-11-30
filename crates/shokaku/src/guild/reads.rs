use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    player::document::Membership,
    proto::{Cs62024, Cs62029, RankInfo, RankUserInfo, Sc62025, Sc62030},
};

const INVALID: u32 = 1;
const INITIAL_CAPITAL: u32 = 20_000;

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DonationRank {
    week: u64,
    month: u32,
    weekly: u32,
    monthly: u32,
    total: u32,
}

impl DonationRank {
    pub fn record(&mut self, now: u32, region: &str) {
        let week = crate::minigame::game_room_coin::week(now, region);
        let month = crate::minigame::game_room_settlement::month(now, region);
        if self.week != week {
            self.week = week;
            self.weekly = 0;
        }
        if self.month != month {
            self.month = month;
            self.monthly = 0;
        }
        self.weekly = self.weekly.saturating_add(1);
        self.monthly = self.monthly.saturating_add(1);
        self.total = self.total.saturating_add(1);
    }

    fn counts(&self, now: u32, region: &str) -> [u32; 3] {
        [
            if self.week == crate::minigame::game_room_coin::week(now, region) {
                self.weekly
            } else {
                0
            },
            if self.month == crate::minigame::game_room_settlement::month(now, region) {
                self.monthly
            } else {
                0
            },
            self.total,
        ]
    }
}

pub struct GuildCapital;
pub struct GuildRank;

impl Packet for GuildCapital {
    const REQUEST: u16 = 62024;
    const RESPONSE: u16 = 62025;
    type Request = Cs62024;
    type Response = Sc62025;
}

impl Packet for GuildRank {
    const REQUEST: u16 = 62029;
    const RESPONSE: u16 = 62030;
    type Request = Cs62029;
    type Response = Sc62030;
}

pub fn capital(ctx: &Ctx<'_>, commander: Commander, req: Cs62024) -> Option<Sc62025> {
    let state = ctx.player_state?;
    if req.r#type != 0 {
        return Some(Sc62025 {
            result: INVALID,
            capital: 0,
        });
    }
    let result = state.write(Some(commander.0), |doc| {
        if !matches!(doc.guild_membership, Membership::Joined) {
            return Err(());
        }
        let logistics = doc
            .guild_logistics
            .get_or_insert_with(crate::guild::logistics::GuildLogisticsState::default);
        if !logistics.capital_initialized {
            logistics.capital = INITIAL_CAPITAL;
            logistics.capital_initialized = true;
        }
        Ok(logistics.capital)
    })?;
    match result {
        Ok(capital) => Some(Sc62025 { result: 0, capital }),
        Err(_) => Some(Sc62025 {
            result: INVALID,
            capital: 0,
        }),
    }
}

pub fn rank(ctx: &Ctx<'_>, commander: Commander, req: Cs62029) -> Option<Sc62030> {
    let (joined, counts) = ctx.player_state?.read(Some(commander.0), |doc| {
        (
            matches!(doc.guild_membership, Membership::Joined),
            doc.guild_logistics.as_ref().map(|state| {
                let rank = match req.r#type {
                    2 => &state.task_rank,
                    3 => &state.operation_rank,
                    _ => &state.donation_rank,
                };
                rank.counts(ctx.clock.unix_seconds(), &doc.region)
            }),
        )
    })?;
    if !joined || !(1..=3).contains(&req.r#type) {
        return Some(Sc62030 { list: Vec::new() });
    }
    Some(Sc62030 {
        list: (1..=3)
            .map(|period| RankInfo {
                period,
                rankuserinfo: counts.filter(|counts| counts[2] > 0).map_or_else(
                    Vec::new,
                    |counts| {
                        vec![RankUserInfo {
                            user_id: commander.0,
                            count: counts[(period - 1) as usize],
                        }]
                    },
                ),
            })
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::DonationRank;

    #[test]
    fn donation_rank_resets_at_japan_week_and_month_boundaries() {
        let mut rank = DonationRank::default();
        rank.record(1_706_713_199, "JP");
        assert_eq!(rank.counts(1_706_713_200, "JP"), [1, 0, 1]);
        rank.record(1_706_713_200, "JP");
        assert_eq!(rank.counts(1_706_713_200, "JP"), [2, 1, 2]);
        assert_eq!(rank.counts(1_707_058_800, "JP"), [0, 1, 2]);
    }
}

#[test]
fn guild_rank_wire_rows_match_the_client_descriptor() {
    use crate::proto::RankInfo;
    use prost::Message;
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
