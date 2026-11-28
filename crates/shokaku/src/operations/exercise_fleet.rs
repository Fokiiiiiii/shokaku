use std::collections::BTreeSet;

use crate::{
    login::roster::Roster,
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{Cs18008, Sc18009},
};

pub struct Update;
impl Packet for Update {
    const REQUEST: u16 = 18008;
    const RESPONSE: u16 = 18009;
    type Request = Cs18008;
    type Response = Sc18009;
}

fn valid_fleet(req: &Cs18008, mut team: impl FnMut(u32, bool) -> Option<bool>) -> bool {
    let mut seen = BTreeSet::new();
    (1..=3).contains(&req.vanguard_ship_id_list.len())
        && (1..=3).contains(&req.main_ship_id_list.len())
        && req
            .vanguard_ship_id_list
            .iter()
            .all(|id| seen.insert(*id) && team(*id, true) == Some(true))
        && req
            .main_ship_id_list
            .iter()
            .all(|id| seen.insert(*id) && team(*id, false) == Some(false))
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, req: Cs18008) -> Option<Sc18009> {
    let snapshot = ctx.snapshot?;
    let state = ctx.player_state?;
    let result = state.write(Some(commander.0), |doc| {
        let roster = Roster::new(snapshot, ctx.grant, doc);
        let valid = valid_fleet(&req, |id, expected| {
            if !roster.owned_ids().contains(&id) {
                return None;
            }
            let ship = roster.ship(id)?;
            let Some(data) = ctx.gamedata else {
                return Some(expected);
            };
            let kind = data.ship_statistics(ship.template_id / 10 * 10 + 1)?.kind?;
            match kind {
                1..=3 | 9 | 11 | 18..=20 | 23 => Some(true),
                4..=7 | 10 | 12 | 13 | 21 | 24 => Some(false),
                _ => None,
            }
        });
        if !valid {
            return Err(());
        }
        doc.exercise.vanguard_ship_id_list = req.vanguard_ship_id_list;
        doc.exercise.main_ship_id_list = req.main_ship_id_list;
        Ok::<_, ()>(())
    });
    Some(Sc18009 {
        result: u32::from(!matches!(result, Some(Ok(())))),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defense_fleet_checks_team_ownership_and_duplicates() {
        let mut req = Cs18008 {
            vanguard_ship_id_list: vec![1],
            main_ship_id_list: vec![2],
        };
        let team = |id, _| match id {
            1 => Some(true),
            2 => Some(false),
            _ => None,
        };
        assert!(valid_fleet(&req, team));
        req.main_ship_id_list = vec![1];
        assert!(!valid_fleet(&req, team));
        req.main_ship_id_list = vec![3];
        assert!(!valid_fleet(&req, team));
        req.main_ship_id_list = vec![2];
        req.vanguard_ship_id_list = vec![2];
        assert!(!valid_fleet(&req, team));
    }
}
