use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

const MAX_ACTIVITY_VALUES: usize = 256;
const MAX_PARTY_SIZE: usize = 5;
const MAX_STORED_TEXT_CHARS: usize = 20;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventPacketData {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub activity: BTreeMap<u32, ActivityValue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub feast: Option<FeastParty>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub feast_parties: BTreeMap<u32, FeastParty>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActivityValue {
    pub int_value: u32,
    pub str_value: String,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeastParty {
    pub day: u32,
    #[serde(default)]
    pub refresh_time: u32,
    pub ship_group_ids: Vec<u32>,
}

impl EventPacketData {
    pub(super) fn saved_party(&self, id: u32, legacy_activity: Option<u32>) -> Option<&FeastParty> {
        self.feast_parties
            .get(&id)
            .or_else(|| self.feast.as_ref().filter(|_| legacy_activity == Some(id)))
    }

    pub fn valid(&self) -> bool {
        self.activity.len() <= MAX_ACTIVITY_VALUES
            && self.activity.iter().all(|(id, value)| {
                *id > 0
                    && value.str_value.chars().count() <= MAX_STORED_TEXT_CHARS
                    && !value.str_value.chars().any(char::is_control)
            })
            && self.feast_parties.len() <= MAX_ACTIVITY_VALUES
            && !self.feast_parties.contains_key(&0)
            && self
                .feast
                .iter()
                .chain(self.feast_parties.values())
                .all(|party| {
                    party.ship_group_ids.len() <= MAX_PARTY_SIZE
                        && party.ship_group_ids.iter().all(|id| *id > 0)
                        && party
                            .ship_group_ids
                            .iter()
                            .copied()
                            .collect::<BTreeSet<_>>()
                            .len()
                            == party.ship_group_ids.len()
                })
    }
}

pub struct FeastRandomShips;
impl Packet for FeastRandomShips {
    const REQUEST: u16 = 26_158;
    const RESPONSE: u16 = 26_159;
    type Request = proto::Cs26158;
    type Response = proto::Sc26159;
}

pub fn feast_random_ships(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs26158,
) -> Option<proto::Sc26159> {
    let now = ctx.clock.unix_seconds();
    let data = ctx.gamedata?;
    let legacy_activity = super::feast_data::legacy_activity(data);
    let groups = &request.ship_group_id;
    if !data
        .activity_template(request.act_id)
        .is_some_and(|row| super::feast_data::is_open_feast(row, now))
        || groups.len() > MAX_PARTY_SIZE
        || groups.contains(&0)
        || groups.iter().copied().collect::<BTreeSet<_>>().len() != groups.len()
    {
        return Some(proto::Sc26159 {
            ret: 1,
            refresh_time: None,
            party_roles: Vec::new(),
        });
    }
    let state = ctx.player_state?;
    let snapshot = ctx.snapshot?;
    let saved = state.write(Some(commander.0), |doc| {
        let local_day = super::operations::local_day(now, &doc.region);
        if doc
            .event_packet_data
            .as_ref()
            .and_then(|data| data.saved_party(request.act_id, legacy_activity))
            .is_some_and(|party| party.day == local_day)
        {
            return Err(());
        }
        let owned_groups = super::feast_data::owned_groups(ctx, snapshot, doc, data);
        if groups.iter().any(|group| !owned_groups.contains(group)) {
            return Err(());
        }
        let events = doc.event_packet_data.get_or_insert_with(Default::default);
        if legacy_activity == Some(request.act_id) {
            events.feast = None;
        }
        events.feast_parties.insert(
            request.act_id,
            FeastParty {
                day: local_day,
                refresh_time: now,
                ship_group_ids: groups.clone(),
            },
        );
        Ok::<_, ()>(())
    });
    if !matches!(saved, Some(Ok(()))) {
        return Some(proto::Sc26159 {
            ret: 1,
            refresh_time: None,
            party_roles: Vec::new(),
        });
    }
    Some(proto::Sc26159 {
        ret: 0,
        refresh_time: Some(now),
        party_roles: party_roles(now, groups),
    })
}

pub(super) fn party_roles(time: u32, groups: &[u32]) -> Vec<proto::PPartyRole> {
    groups
        .iter()
        .enumerate()
        .map(|(i, &tid)| proto::PPartyRole {
            tid,
            bubble: ((u64::from(time) + i as u64) % 5 + 1) as u32,
            speech_bubble: ((u64::from(time) + i as u64) % 2 + 1) as u32,
        })
        .collect()
}

pub struct ActivityStore;
impl Packet for ActivityStore {
    const REQUEST: u16 = 26_160;
    const RESPONSE: u16 = 26_161;
    type Request = proto::Cs26160;
    type Response = proto::Sc26161;
}

pub fn activity_store(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs26160,
) -> Option<proto::Sc26161> {
    let text = request.str_value.unwrap_or_default();
    if request.act_id == 0
        || text.chars().count() > MAX_STORED_TEXT_CHARS
        || text.chars().any(char::is_control)
        || ctx
            .gamedata
            .and_then(|data| data.activity_template(request.act_id))
            .and_then(|activity| activity.get("type"))
            .and_then(serde_json::Value::as_u64)
            != Some(113)
    {
        return Some(proto::Sc26161 { result: 1 });
    }
    let state = ctx.player_state?;
    let result = state.write(Some(commander.0), |doc| {
        let data = doc.event_packet_data.get_or_insert_with(Default::default);
        if !data.activity.contains_key(&request.act_id)
            && data.activity.len() >= MAX_ACTIVITY_VALUES
        {
            return Err(());
        }
        data.activity.insert(
            request.act_id,
            ActivityValue {
                int_value: request.int_value.unwrap_or_default(),
                str_value: text,
            },
        );
        Ok::<_, ()>(())
    });
    Some(proto::Sc26161 {
        result: u32::from(!matches!(result, Some(Ok(())))),
    })
}

pub struct MainSceneTracking;
impl Packet for MainSceneTracking {
    const REQUEST: u16 = 28_090;
    const RESPONSE: u16 = 0;
    type Request = proto::Cs28090;
    type Response = proto::Cs28090;
}

pub fn main_scene_tracking(
    _ctx: &Ctx<'_>,
    _commander: Commander,
    _request: Option<proto::Cs28090>,
) {
}

pub struct LoveLetterMailCheck;
impl Packet for LoveLetterMailCheck {
    const REQUEST: u16 = 30_016;
    const RESPONSE: u16 = 30_017;
    type Request = proto::Cs30016;
    type Response = proto::Sc30017;
}

pub fn love_letter_mail_check(
    _ctx: &Ctx<'_>,
    _commander: Commander,
    _request: proto::Cs30016,
) -> Option<proto::Sc30017> {
    Some(proto::Sc30017 { years: Vec::new() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn activity_text_limit_and_feast_party_shape_are_validated() {
        let mut data = EventPacketData::default();
        data.activity.insert(
            1,
            ActivityValue {
                int_value: 7,
                str_value: "ship name".into(),
            },
        );
        data.feast = Some(FeastParty {
            day: 10,
            refresh_time: 0,
            ship_group_ids: vec![1, 2, 3, 4, 5],
        });
        assert!(data.valid());
        data.activity.get_mut(&1).unwrap().str_value = "x".repeat(MAX_STORED_TEXT_CHARS + 1);
        assert!(!data.valid());
    }
}
