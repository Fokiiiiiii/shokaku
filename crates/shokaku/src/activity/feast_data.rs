use crate::{
    network::router::{Commander, Ctx, Router},
    packet::Packet,
    proto::*,
};
use serde_json::Value;
use std::collections::BTreeSet;

const FEAST_ACTIVITY_TYPE: u64 = 104;
const DEFAULT_PARTY_SIZE: usize = 5;

pub struct FeastData;
impl Packet for FeastData {
    const REQUEST: u16 = 26156;
    const RESPONSE: u16 = 26157;
    type Request = Cs26156;
    type Response = Sc26157;
}

pub fn router(router: Router) -> Router {
    router.authed::<FeastData, _>(get_feast_data)
}

pub fn get_feast_data(ctx: &Ctx<'_>, commander: Commander, req: Cs26156) -> Option<Sc26157> {
    let Some(data) = ctx.gamedata else {
        return Some(empty_response(1));
    };
    let Some(activity) = data.activity_template(req.act_id) else {
        return Some(empty_response(1));
    };
    let now = ctx.clock.unix_seconds();
    if !is_open_feast(activity, now) {
        return Some(empty_response(1));
    }

    let (party_size, invited_groups) = feast_config(activity, data);
    let legacy_activity = legacy_activity(data);
    let snapshot = ctx.snapshot?;
    let (refresh_time, party_groups) = ctx.player_state?.read(Some(commander.0), |doc| {
        if let Some(party) = doc
            .event_packet_data
            .as_ref()
            .and_then(|state| state.saved_party(req.act_id, legacy_activity))
        {
            return (party.refresh_time, party.ship_group_ids.clone());
        }
        let groups = owned_groups(ctx, snapshot, doc, data);
        (0, choose_party(&groups, &invited_groups, party_size))
    })?;

    Some(feast_response(refresh_time, party_groups, invited_groups))
}

fn empty_response(ret: u32) -> Sc26157 {
    Sc26157 {
        ret,
        party_roles: Vec::new(),
        special_roles: Vec::new(),
        refresh_time: Some(0),
    }
}

fn feast_response(now: u32, party_groups: Vec<u32>, invited_groups: Vec<u32>) -> Sc26157 {
    Sc26157 {
        ret: 0,
        party_roles: super::event_packet_data::party_roles(now, &party_groups),
        special_roles: invited_groups
            .into_iter()
            .map(|group| PSpecialRole {
                tid: group,
                state: 0,
                gift: 0,
            })
            .collect(),
        refresh_time: Some(now),
    }
}

pub(super) fn owned_groups(
    ctx: &Ctx<'_>,
    snapshot: &crate::login::snapshot::Snapshot,
    doc: &crate::player::document::PlayerDocument,
    data: &crate::player::gamedata::GameData,
) -> BTreeSet<u32> {
    let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
    roster
        .owned_ids()
        .iter()
        .filter_map(|id| roster.ship(*id))
        .map(|ship| {
            data.ship_template(ship.template_id)
                .map_or(ship.template_id / 10, |template| template.group_type)
        })
        .collect()
}

fn choose_party(owned: &BTreeSet<u32>, invited: &[u32], size: usize) -> Vec<u32> {
    owned
        .iter()
        .copied()
        .filter(|group| !invited.contains(group))
        .take(size)
        .collect()
}

fn feast_config(activity: &Value, data: &crate::player::gamedata::GameData) -> (usize, Vec<u32>) {
    let config = activity
        .get("config_data")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let party_size = config
        .first()
        .and_then(Value::as_u64)
        .and_then(|size| usize::try_from(size).ok())
        .filter(|size| *size > 0)
        .unwrap_or(DEFAULT_PARTY_SIZE);
    let mut invited = BTreeSet::new();
    if let Some(ids) = config.get(2).and_then(Value::as_array) {
        for id in ids.iter().filter_map(Value::as_u64) {
            let Ok(id) = u32::try_from(id) else {
                continue;
            };
            if let Some(group) = data
                .party_invitation(id)
                .and_then(|row| row.get("groupid"))
                .and_then(Value::as_u64)
                .and_then(|group| u32::try_from(group).ok())
            {
                invited.insert(group);
            }
        }
    }
    (party_size, invited.into_iter().collect())
}

pub(super) fn legacy_activity(data: &crate::player::gamedata::GameData) -> Option<u32> {
    let mut ids = data
        .world_configs("activity_template")
        .filter(|(_, row)| row.get("type").and_then(Value::as_u64) == Some(FEAST_ACTIVITY_TYPE));
    let (id, _) = ids.next()?;
    ids.next().is_none().then_some(id)
}

pub(super) fn is_open_feast(activity: &Value, now: u32) -> bool {
    if activity.get("type").and_then(Value::as_u64) != Some(FEAST_ACTIVITY_TYPE) {
        return false;
    }
    let Some(range) = activity.get("time").and_then(Value::as_array) else {
        return true;
    };
    if range.len() != 2 {
        return true;
    }
    date_time(&range[0])
        .zip(date_time(&range[1]))
        .is_none_or(|(start, end)| now >= start && now <= end)
}

fn date_time(value: &Value) -> Option<u32> {
    let pair = value.as_array()?;
    let date = pair.first()?.as_array()?;
    let year = i32::try_from(date.first()?.as_u64()?).ok()?;
    let month = u32::try_from(date.get(1)?.as_u64()?).ok()?;
    let day = u32::try_from(date.get(2)?.as_u64()?).ok()?;
    let time = pair.get(1).and_then(Value::as_array);
    let hour = time
        .and_then(|row| row.first())
        .and_then(Value::as_u64)
        .unwrap_or(0) as u32;
    let minute = time
        .and_then(|row| row.get(1))
        .and_then(Value::as_u64)
        .unwrap_or(0) as u32;
    let second = time
        .and_then(|row| row.get(2))
        .and_then(Value::as_u64)
        .unwrap_or(0) as u32;
    if !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || hour > 23
        || minute > 59
        || second > 59
    {
        return None;
    }
    let y = year - i32::from(month <= 2);
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (month as i32 + if month > 2 { -3 } else { 9 }) + 2) / 5 + day as i32 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = i64::from(era * 146097 + doe - 719468);
    u32::try_from(days * 86_400 + i64::from(hour * 3600 + minute * 60 + second)).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feast_activity_window_and_default_party_size_are_usable() {
        let activity = serde_json::json!({
            "type": 104,
            "time": [[[2026, 1, 1], [0, 0, 0]], [[2026, 12, 31], [23, 59, 59]]],
            "config_data": [3, [], []]
        });
        assert!(is_open_feast(&activity, 1_782_000_000));
        assert!(!is_open_feast(&activity, 1_700_000_000));
        assert_eq!(activity["config_data"][0], 3);
    }

    #[test]
    fn feast_party_uses_owned_groups_and_respects_configured_size() {
        let owned = BTreeSet::from([1, 2, 3, 4, 5]);
        assert_eq!(choose_party(&owned, &[2, 4], 2), vec![1, 3]);
    }

    #[test]
    fn feast_success_response_contains_party_invites_and_refresh_time() {
        let response = feast_response(1234, vec![10], vec![20]);
        assert_eq!(response.ret, 0);
        assert_eq!(response.party_roles[0].tid, 10);
        assert!(response.party_roles[0].bubble > 0);
        assert_eq!(response.special_roles[0].tid, 20);
        assert_eq!(response.special_roles[0].state, 0);
        assert_eq!(response.refresh_time, Some(1234));
    }
}
