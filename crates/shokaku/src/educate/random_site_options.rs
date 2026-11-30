use super::child_state::INVALID;
use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{ChildInfo, ChildSiteOption, Cs27045, Sc27046},
};
use prost::Message;

const RANDOM_SITE_OPTION_GROUPS: &[(u32, &[&[u32]])] = &[
    (
        131,
        &[
            &[1314, 1315, 1316, 1317, 1318, 1319, 1320],
            &[13142, 13152, 13162, 13172, 13182, 13192, 13202],
        ],
    ),
    (
        141,
        &[
            &[1414, 1415, 1416, 1417, 1418, 1419, 1420],
            &[14142, 14152, 14162, 14172, 14182, 14192, 14202],
        ],
    ),
];
pub struct GetRandomOptions;
impl Packet for GetRandomOptions {
    const REQUEST: u16 = 27045;
    const RESPONSE: u16 = 27046;
    type Request = Cs27045;
    type Response = Sc27046;
}
pub fn get_random_options(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: Cs27045,
) -> Option<Sc27046> {
    let (result, opts) = if request.r#type == 1 {
        let week = ctx
            .player_state
            .and_then(|state| {
                state.read(Some(commander.0), |document| {
                    let bytes = document.educate.as_deref()?;
                    let child = ChildInfo::decode(bytes).ok()?;
                    Some(child.cur_time.month.saturating_mul(53) + child.cur_time.week)
                })
            })
            .flatten()
            .unwrap_or(0);
        (
            0,
            RANDOM_SITE_OPTION_GROUPS
                .iter()
                .map(|(site_id, groups)| ChildSiteOption {
                    site_id: *site_id,
                    option_ids: groups
                        .iter()
                        .enumerate()
                        .map(|(index, group)| {
                            let seed = commander
                                .0
                                .wrapping_add(week.wrapping_mul(31))
                                .wrapping_add(site_id.wrapping_mul(17))
                                .wrapping_add(index as u32);
                            group[(seed as usize) % group.len()]
                        })
                        .collect(),
                })
                .collect(),
        )
    } else {
        (INVALID, Vec::new())
    };
    Some(Sc27046 { result, opts })
}
