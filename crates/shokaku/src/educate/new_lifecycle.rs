use crate::{packet::Packet, player::gamedata::GameData, proto};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const INVALID: u32 = 1;
const MAX_CHARACTERS: usize = 2;
const NAME_MIN_WIDTH: usize = 4;
const NAME_MAX_WIDTH: usize = 14;
const EVENT_SYSTEM: u32 = 1;
const ASSESS_SYSTEM: u32 = 6;
const TOPIC_SYSTEM: u32 = 3;
const EMPTY_NODE: u32 = 0;
const MAIN_EVENTS: [MainEventConfig; 39] = [
    MainEventConfig {
        character: 1,
        difficulty: 0,
        round: 2,
        tag1: 440,
        tag2: 440,
    },
    MainEventConfig {
        character: 1,
        difficulty: 0,
        round: 3,
        tag1: 442,
        tag2: 441,
    },
    MainEventConfig {
        character: 1,
        difficulty: 0,
        round: 5,
        tag1: 444,
        tag2: 443,
    },
    MainEventConfig {
        character: 1,
        difficulty: 0,
        round: 6,
        tag1: 446,
        tag2: 445,
    },
    MainEventConfig {
        character: 1,
        difficulty: 0,
        round: 7,
        tag1: 448,
        tag2: 447,
    },
    MainEventConfig {
        character: 1,
        difficulty: 0,
        round: 8,
        tag1: 450,
        tag2: 449,
    },
    MainEventConfig {
        character: 1,
        difficulty: 0,
        round: 9,
        tag1: 452,
        tag2: 451,
    },
    MainEventConfig {
        character: 1,
        difficulty: 0,
        round: 10,
        tag1: 454,
        tag2: 453,
    },
    MainEventConfig {
        character: 1,
        difficulty: 0,
        round: 11,
        tag1: 455,
        tag2: 455,
    },
    MainEventConfig {
        character: 1,
        difficulty: 0,
        round: 13,
        tag1: 457,
        tag2: 456,
    },
    MainEventConfig {
        character: 1,
        difficulty: 0,
        round: 15,
        tag1: 459,
        tag2: 458,
    },
    MainEventConfig {
        character: 1,
        difficulty: 0,
        round: 17,
        tag1: 461,
        tag2: 460,
    },
    MainEventConfig {
        character: 1,
        difficulty: 0,
        round: 20,
        tag1: 463,
        tag2: 462,
    },
    MainEventConfig {
        character: 2,
        difficulty: 0,
        round: 2,
        tag1: 3400001,
        tag2: 3400003,
    },
    MainEventConfig {
        character: 2,
        difficulty: 0,
        round: 3,
        tag1: 3400002,
        tag2: 3400004,
    },
    MainEventConfig {
        character: 2,
        difficulty: 0,
        round: 5,
        tag1: 3400005,
        tag2: 3400005,
    },
    MainEventConfig {
        character: 2,
        difficulty: 0,
        round: 6,
        tag1: 3400006,
        tag2: 3400024,
    },
    MainEventConfig {
        character: 2,
        difficulty: 0,
        round: 7,
        tag1: 3400008,
        tag2: 3400011,
    },
    MainEventConfig {
        character: 2,
        difficulty: 0,
        round: 8,
        tag1: 3400009,
        tag2: 3400012,
    },
    MainEventConfig {
        character: 2,
        difficulty: 0,
        round: 9,
        tag1: 3400010,
        tag2: 3400013,
    },
    MainEventConfig {
        character: 2,
        difficulty: 0,
        round: 10,
        tag1: 3400015,
        tag2: 3400014,
    },
    MainEventConfig {
        character: 2,
        difficulty: 0,
        round: 11,
        tag1: 3400016,
        tag2: 3400025,
    },
    MainEventConfig {
        character: 2,
        difficulty: 0,
        round: 13,
        tag1: 3400017,
        tag2: 3400020,
    },
    MainEventConfig {
        character: 2,
        difficulty: 0,
        round: 15,
        tag1: 3400018,
        tag2: 3400021,
    },
    MainEventConfig {
        character: 2,
        difficulty: 0,
        round: 17,
        tag1: 3400019,
        tag2: 3400022,
    },
    MainEventConfig {
        character: 2,
        difficulty: 0,
        round: 20,
        tag1: 3400023,
        tag2: 3400026,
    },
    MainEventConfig {
        character: 2,
        difficulty: 1,
        round: 2,
        tag1: 3400001,
        tag2: 3400003,
    },
    MainEventConfig {
        character: 2,
        difficulty: 1,
        round: 3,
        tag1: 3400002,
        tag2: 3400004,
    },
    MainEventConfig {
        character: 2,
        difficulty: 1,
        round: 5,
        tag1: 3400005,
        tag2: 3400005,
    },
    MainEventConfig {
        character: 2,
        difficulty: 1,
        round: 6,
        tag1: 3400006,
        tag2: 3400024,
    },
    MainEventConfig {
        character: 2,
        difficulty: 1,
        round: 7,
        tag1: 3400008,
        tag2: 3400011,
    },
    MainEventConfig {
        character: 2,
        difficulty: 1,
        round: 8,
        tag1: 3400009,
        tag2: 3400012,
    },
    MainEventConfig {
        character: 2,
        difficulty: 1,
        round: 9,
        tag1: 3400010,
        tag2: 3400013,
    },
    MainEventConfig {
        character: 2,
        difficulty: 1,
        round: 10,
        tag1: 3400015,
        tag2: 3400014,
    },
    MainEventConfig {
        character: 2,
        difficulty: 1,
        round: 11,
        tag1: 3400016,
        tag2: 3400025,
    },
    MainEventConfig {
        character: 2,
        difficulty: 1,
        round: 13,
        tag1: 3400017,
        tag2: 3400020,
    },
    MainEventConfig {
        character: 2,
        difficulty: 1,
        round: 15,
        tag1: 3400018,
        tag2: 3400021,
    },
    MainEventConfig {
        character: 2,
        difficulty: 1,
        round: 17,
        tag1: 3400019,
        tag2: 3400022,
    },
    MainEventConfig {
        character: 2,
        difficulty: 1,
        round: 20,
        tag1: 3400023,
        tag2: 3400026,
    },
];
const ASSESSMENTS: [AssessmentConfig; 12] = [
    AssessmentConfig {
        character: 1,
        difficulty: 0,
        round: 5,
        thresholds: [0, 75, 150, 200],
        nodes: [31001, 31003, 31005, 31007],
    },
    AssessmentConfig {
        character: 1,
        difficulty: 0,
        round: 10,
        thresholds: [0, 375, 750, 1000],
        nodes: [31011, 31013, 31015, 31017],
    },
    AssessmentConfig {
        character: 1,
        difficulty: 0,
        round: 15,
        thresholds: [0, 750, 1500, 2000],
        nodes: [31021, 31023, 31025, 31027],
    },
    AssessmentConfig {
        character: 1,
        difficulty: 0,
        round: 20,
        thresholds: [0, 1500, 3000, 4000],
        nodes: [31031, 31033, 31035, 31037],
    },
    AssessmentConfig {
        character: 2,
        difficulty: 0,
        round: 5,
        thresholds: [0, 75, 150, 200],
        nodes: [3500001, 3500003, 3500005, 3500007],
    },
    AssessmentConfig {
        character: 2,
        difficulty: 0,
        round: 10,
        thresholds: [0, 375, 750, 1000],
        nodes: [3500101, 3500103, 3500105, 3500107],
    },
    AssessmentConfig {
        character: 2,
        difficulty: 0,
        round: 15,
        thresholds: [0, 750, 1500, 2000],
        nodes: [3500201, 3500203, 3500205, 3500207],
    },
    AssessmentConfig {
        character: 2,
        difficulty: 0,
        round: 20,
        thresholds: [0, 1500, 3000, 4000],
        nodes: [3500301, 3500303, 3500305, 3500307],
    },
    AssessmentConfig {
        character: 2,
        difficulty: 1,
        round: 5,
        thresholds: [0, 75, 150, 200],
        nodes: [3501001, 3501003, 3501005, 3501007],
    },
    AssessmentConfig {
        character: 2,
        difficulty: 1,
        round: 10,
        thresholds: [0, 375, 750, 1000],
        nodes: [3501101, 3501103, 3501105, 3501107],
    },
    AssessmentConfig {
        character: 2,
        difficulty: 1,
        round: 15,
        thresholds: [0, 750, 1500, 2000],
        nodes: [3501201, 3501203, 3501205, 3501207],
    },
    AssessmentConfig {
        character: 2,
        difficulty: 1,
        round: 20,
        thresholds: [0, 1500, 3000, 4000],
        nodes: [3501301, 3501303, 3501305, 3501307],
    },
];
const CHARACTER_IDS: [u32; 2] = [1, 2];
const OCEANA_ENDINGS: [u32; 15] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
const EXPLORER_ENDINGS: [u32; 15] = [
    101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115,
];

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewEducateState {
    #[serde(default)]
    pub characters: BTreeMap<u32, NewEducateCharacter>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewEducateCharacter {
    pub tb: Vec<u8>,
    pub permanent: Vec<u8>,
    #[serde(default)]
    pub extra_drop_round: u32,
    #[serde(default)]
    pub map_round: u32,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub map_ship_levels: BTreeMap<u32, u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub map_pending: Vec<(u32, u32, i32)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub map_bonus_pending: Vec<(u32, u32, i32)>,
    #[serde(default)]
    pub seen_chats: Vec<u32>,
    #[serde(default)]
    pub endings: Vec<u32>,
    #[serde(default)]
    pub finished_endings: Vec<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub assessment_bonus: Vec<(u32, u32, i32)>,
    #[serde(default)]
    pub best_attr_sum: u32,
}

struct AssessmentConfig {
    character: u32,
    difficulty: u32,
    round: u32,
    thresholds: [u32; 4],
    nodes: [u32; 4],
}

struct MainEventConfig {
    character: u32,
    difficulty: u32,
    round: u32,
    tag1: u32,
    tag2: u32,
}

impl NewEducateState {
    pub fn valid(&self) -> bool {
        self.characters.len() <= MAX_CHARACTERS
            && self.characters.iter().all(|(id, character)| {
                CHARACTER_IDS.contains(id)
                    && decode_tb(&character.tb).is_some_and(|tb| tb.id == *id)
                    && decode_permanent(&character.permanent).is_some_and(|permanent| {
                        permanent.ng_plus_count != 0
                            && permanent.endings.len() <= 15
                            && permanent.active_endings.len() <= 15
                            && permanent
                                .endings
                                .iter()
                                .all(|ending| ending_character(*ending) == Some(*id))
                            && permanent
                                .active_endings
                                .iter()
                                .all(|ending| ending_character(*ending) == Some(*id))
                    })
                    && character.seen_chats.len() <= 1024
                    && character.endings.len() <= 15
                    && character.finished_endings.len() <= 15
                    && unique(&character.endings)
                    && unique(&character.finished_endings)
                    && character
                        .endings
                        .iter()
                        .all(|ending| ending_character(*ending) == Some(*id))
                    && character
                        .finished_endings
                        .iter()
                        .all(|ending| ending_character(*ending) == Some(*id))
            })
    }
}

fn unique(values: &[u32]) -> bool {
    let mut seen = std::collections::BTreeSet::new();
    values.iter().all(|value| seen.insert(*value))
}

pub struct Request;
impl Packet for Request {
    const REQUEST: u16 = 29001;
    const RESPONSE: u16 = 29002;
    type Request = proto::Cs29001;
    type Response = proto::Sc29002;
}

pub struct GetEndings;
impl Packet for GetEndings {
    const REQUEST: u16 = 29003;
    const RESPONSE: u16 = 29004;
    type Request = proto::Cs29003;
    type Response = proto::Sc29004;
}

pub struct SelectEnding;
impl Packet for SelectEnding {
    const REQUEST: u16 = 29005;
    const RESPONSE: u16 = 29006;
    type Request = proto::Cs29005;
    type Response = proto::Sc29006;
}

pub struct Reset;
impl Packet for Reset {
    const REQUEST: u16 = 29007;
    const RESPONSE: u16 = 29008;
    type Request = proto::Cs29007;
    type Response = proto::Sc29008;
}

pub struct SetCall;
impl Packet for SetCall {
    const REQUEST: u16 = 29009;
    const RESPONSE: u16 = 29010;
    type Request = proto::Cs29009;
    type Response = proto::Sc29010;
}

pub struct MainEvent;
impl Packet for MainEvent {
    const REQUEST: u16 = 29011;
    const RESPONSE: u16 = 29012;
    type Request = proto::Cs29011;
    type Response = proto::Sc29012;
}

pub struct Assess;
impl Packet for Assess {
    const REQUEST: u16 = 29013;
    const RESPONSE: u16 = 29014;
    type Request = proto::Cs29013;
    type Response = proto::Sc29014;
}

pub struct GetTopics;
impl Packet for GetTopics {
    const REQUEST: u16 = 29015;
    const RESPONSE: u16 = 29016;
    type Request = proto::Cs29015;
    type Response = proto::Sc29016;
}

fn empty_drops() -> proto::Tbdrops {
    proto::Tbdrops {
        base_drop: Vec::new(),
        benefit_drop: Vec::new(),
        display: proto::Tbdisplay::default(),
    }
}

fn assess_config(tb: &proto::Tbinfo) -> Option<&'static AssessmentConfig> {
    ASSESSMENTS.iter().find(|config| {
        config.character == tb.id
            && config.difficulty == tb.difficulty
            && config.round == tb.round.round
    })
}

fn main_event_node(tb: &proto::Tbinfo) -> u32 {
    let Some(config) = MAIN_EVENTS.iter().find(|config| {
        config.character == tb.id
            && config.difficulty == tb.difficulty
            && config.round == tb.round.round
    }) else {
        return EMPTY_NODE;
    };
    let personality_id = match tb.id {
        1 => 201,
        2 => 305,
        _ => return EMPTY_NODE,
    };
    let personality = tb
        .res
        .attrs
        .iter()
        .find(|attribute| attribute.key == personality_id)
        .map_or(0, |attribute| attribute.value);
    if (150..=300).contains(&personality) {
        config.tag2
    } else {
        config.tag1
    }
}

fn assessed_rank(tb: &proto::Tbinfo, config: &AssessmentConfig) -> u32 {
    let attribute_ids: &[u32] = match tb.id {
        1 => &[101, 102, 103, 104],
        2 => &[301, 302, 303, 304],
        _ => &[],
    };
    let total = tb
        .res
        .attrs
        .iter()
        .filter(|attribute| attribute_ids.contains(&attribute.key))
        .map(|attribute| attribute.value)
        .sum::<u32>();
    config
        .thresholds
        .iter()
        .rposition(|threshold| total >= *threshold)
        .map_or(1, |index| index as u32 + 1)
}

fn assessment(data: Option<&GameData>, tb: &proto::Tbinfo) -> Option<(u32, u32, bool)> {
    if tb.round.in_temp != 0 {
        return None;
    }
    let Some(data) = data.filter(|data| !data.child2_target.is_empty()) else {
        let config = assess_config(tb)?;
        let rank = assessed_rank(tb, config);
        return Some((rank, config.nodes[rank as usize - 1], false));
    };
    let row = super::new_rules::round(data, tb)?;
    let target = data
        .child2_target
        .get(&super::new_rules::field(row, "target_id")?)?;
    let total = super::new_rules::attr_sum(tb) as f64;
    let endless = tb.round.round > super::new_rules::last_round(Some(data), tb);
    let factor = if endless {
        let key = if tb.difficulty == 0 {
            "child2_endless_loop_extra_factor"
        } else {
            "child2_endless_loop_extra_factor_hard"
        };
        let factors = data
            .gameset(key)
            .and_then(|entry| entry.description.as_ref())
            .and_then(serde_json::Value::as_array);
        let multiplier = factors
            .and_then(|factors| {
                let round = u64::from(tb.round.round);
                factors
                    .iter()
                    .find(|v| {
                        v[0].as_u64().is_some_and(|min| min <= round)
                            && v[1].as_u64().is_some_and(|max| round <= max)
                    })
                    .or_else(|| factors.last())
            })
            .and_then(|v| v[2].as_f64())
            .unwrap_or(1.0);
        multiplier
            * row["endless_factor"]
                .as_str()
                .and_then(|s| s.parse::<f64>().ok())
                .unwrap_or(1.0)
    } else {
        1.0
    };
    let thresholds = target["attr_sum_level"].as_array()?;
    let rank = thresholds
        .iter()
        .rposition(|v| {
            v.as_f64()
                .is_some_and(|threshold| total >= threshold * factor)
        })
        .map_or(thresholds.len(), |i| i + 1);
    let node = super::new_rules::u32_value(target["result_node"].get(rank.checked_sub(1)?)?)?;
    let failed = endless
        && target["attr_sum"]
            .as_f64()
            .is_some_and(|goal| total < goal * factor);
    Some((rank as u32, node, failed))
}

pub(super) fn has_assessment(data: Option<&GameData>, tb: &proto::Tbinfo) -> bool {
    assessment(data, tb).is_some()
}

pub(super) fn assessment_finished(data: Option<&GameData>, tb: &proto::Tbinfo) -> bool {
    !has_assessment(data, tb)
        || tb.fsm.cache[0]
            .cache_eval
            .first()
            .is_some_and(|state| state.is_finished != 0)
}

pub fn set_call(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29009,
) -> Option<proto::Sc29010> {
    let name_width: usize = request
        .name
        .chars()
        .map(|c| if c.is_ascii() { 1 } else { 2 })
        .sum();
    if !CHARACTER_IDS.contains(&request.id)
        || !(NAME_MIN_WIDTH..=NAME_MAX_WIDTH).contains(&name_width)
        || request.name.chars().any(char::is_control)
    {
        return Some(proto::Sc29010 { result: INVALID });
    }
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        let mut tb = decode_tb(&character.tb).ok_or(())?;
        tb.name = request.name;
        character.tb = tb.encode_to_vec();
        Ok::<_, ()>(())
    })?;
    Some(proto::Sc29010 {
        result: if result.is_ok() { 0 } else { INVALID },
    })
}

pub fn main_event(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29011,
) -> Option<proto::Sc29012> {
    if !CHARACTER_IDS.contains(&request.id) {
        return Some(proto::Sc29012 {
            result: INVALID,
            first_node: EMPTY_NODE,
        });
    }
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        let mut tb = decode_tb(&character.tb).ok_or(())?;
        let first_node = ctx
            .gamedata
            .and_then(|data| super::new_rules::round(data, &tb))
            .map_or_else(
                || main_event_node(&tb),
                |round| {
                    let attr = if tb.id == 1 { 201 } else { 305 };
                    let tag = if super::new_rules::own(&tb, 1, attr) >= 150 {
                        "tag2"
                    } else {
                        "tag1"
                    };
                    round["main_event_node_id"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .find(|pair| pair[0].as_str() == Some(tag))
                        .and_then(|pair| super::new_rules::u32_value(&pair[1]))
                        .unwrap_or(0)
                },
            );
        tb.fsm.system_no = EVENT_SYSTEM;
        tb.fsm.current_node = first_node;
        character.tb = tb.encode_to_vec();
        Ok::<_, ()>(first_node)
    })?;
    Some(proto::Sc29012 {
        result: if result.is_ok() { 0 } else { INVALID },
        first_node: result.unwrap_or(EMPTY_NODE),
    })
}

pub(crate) fn rank_endless_wave(
    character: &NewEducateCharacter,
    tb: &proto::Tbinfo,
    data: Option<&GameData>,
) -> Option<u32> {
    let permanent = proto::Tbpermanent::decode(character.permanent.as_slice()).ok()?;
    Some(
        permanent
            .max_round
            .saturating_sub(super::new_rules::last_round(data, tb)),
    )
}

fn rank_attr_sum(tb: &proto::Tbinfo) -> u32 {
    let keys = if tb.id == 1 { 101..=104 } else { 301..=304 };
    tb.res
        .attrs
        .iter()
        .filter(|attr| keys.contains(&attr.key))
        .map(|attr| attr.value)
        .fold(0, u32::saturating_add)
}

pub fn assess(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29013,
) -> Option<proto::Sc29014> {
    if !CHARACTER_IDS.contains(&request.id) || !(1..=4).contains(&request.rank) {
        return Some(proto::Sc29014 {
            result: INVALID,
            first_node: EMPTY_NODE,
            drop: empty_drops(),
        });
    }
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        let mut tb = decode_tb(&character.tb).ok_or(())?;
        let (rank, node, failed) = assessment(ctx.gamedata, &tb).ok_or(())?;
        if tb.fsm.system_no != ASSESS_SYSTEM
            || rank != request.rank
            || (ctx.gamedata.is_some()
                && (tb.fsm.current_node != 0 || assessment_finished(ctx.gamedata, &tb)))
        {
            return Err(());
        }
        tb.fsm.system_no = ASSESS_SYSTEM;
        tb.fsm.current_node = node;
        tb.eval_fail = u32::from(failed);
        if let Some(cache) = tb.fsm.cache.first_mut() {
            cache.cache_eval = vec![proto::Tbfsmcacheeval { is_finished: 1 }];
        } else {
            return Err(());
        }
        if let Some(evaluation) = tb
            .evaluations
            .iter_mut()
            .find(|evaluation| evaluation.key == tb.round.round)
        {
            evaluation.value = request.rank;
        } else {
            tb.evaluations.push(proto::Kvdata {
                key: tb.round.round,
                value: request.rank,
            });
        }
        let first_node = tb.fsm.current_node;
        character.best_attr_sum = character.best_attr_sum.max(rank_attr_sum(&tb));
        character.assessment_bonus = super::new_rules::triggered(ctx.gamedata, &tb, 17);
        character.tb = tb.encode_to_vec();
        Ok::<_, ()>((first_node, empty_drops()))
    })?;
    let (status, first_node, drop) = match result {
        Ok((first_node, drop)) => (0, first_node, drop),
        Err(_) => (INVALID, EMPTY_NODE, empty_drops()),
    };
    Some(proto::Sc29014 {
        result: status,
        first_node,
        drop,
    })
}

fn choose_topic(candidates: &[u32], random_below: impl FnOnce(u32) -> u32) -> Vec<u32> {
    if candidates.is_empty() {
        Vec::new()
    } else {
        vec![candidates[(random_below(candidates.len() as u32) % candidates.len() as u32) as usize]]
    }
}

pub fn get_topics(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29015,
) -> Option<proto::Sc29016> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        let mut tb = decode_tb(&character.tb).ok_or(())?;
        let cache = tb.fsm.cache.first_mut().ok_or(())?;
        if cache.cache_chat.is_empty() {
            let candidates: Vec<_> = crate::educate::new_choices::topic_ids(request.id)
                .filter(|id| !character.seen_chats.contains(id))
                .collect();
            let chats = if tb.round.in_temp != 0 || tb.fsm.current_node != 0 {
                Vec::new()
            } else {
                choose_topic(&candidates, |limit| {
                    let mut bytes = [0; 4];
                    if getrandom::fill(&mut bytes).is_err() {
                        return 0;
                    }
                    u32::from_le_bytes(bytes) % limit
                })
            };
            cache.cache_chat.push(proto::Tbfsmcachechat {
                finished: u32::from(chats.is_empty()),
                chats,
            });
        }
        let chats = cache.cache_chat[0].chats.clone();
        if tb.fsm.current_node != 0 && tb.fsm.system_no == ASSESS_SYSTEM {
            tb.fsm.current_node = 0;
            tb.fsm.system_no = TOPIC_SYSTEM;
        } else if tb.fsm.current_node == 0
            && tb.fsm.system_no != 5
            && tb.fsm.system_no != ASSESS_SYSTEM
        {
            tb.fsm.system_no = TOPIC_SYSTEM;
        }
        character.tb = tb.encode_to_vec();
        Ok::<_, ()>(chats)
    })?;
    Some(proto::Sc29016 {
        result: if result.is_ok() { 0 } else { INVALID },
        chats: result.unwrap_or_default(),
    })
}

fn ending_character(id: u32) -> Option<u32> {
    match id {
        1..=15 => Some(1),
        101..=115 => Some(2),
        _ => None,
    }
}

fn decode_tb(bytes: &[u8]) -> Option<proto::Tbinfo> {
    proto::Tbinfo::decode(bytes)
        .ok()
        .filter(|tb| tb.id != 0 && tb.fsm.cache.len() == 1 && tb.round.round != 0)
}

fn decode_permanent(bytes: &[u8]) -> Option<proto::Tbpermanent> {
    proto::Tbpermanent::decode(bytes)
        .ok()
        .filter(|data| data.ng_plus_count != 0)
}

fn initial_tb(id: u32, difficulty: u32) -> proto::Tbinfo {
    let (attrs, resources) = match (id, difficulty) {
        (1, 0) => (
            vec![(101, 0), (102, 0), (103, 0), (104, 0), (201, 155)],
            vec![(1, 50), (2, 50), (3, 0), (4, 50)],
        ),
        (2, 0) => (
            vec![(301, 0), (302, 0), (303, 0), (304, 0), (305, 145)],
            vec![
                (301, 50),
                (302, 50),
                (303, 0),
                (304, 50),
                (305, 1),
                (306, 5),
            ],
        ),
        (2, 1) => (
            vec![(301, 0), (302, 0), (303, 0), (304, 0), (305, 145)],
            vec![
                (301, 50),
                (302, 50),
                (303, 0),
                (304, 50),
                (305, 1),
                (306, 5),
            ],
        ),
        _ => unreachable!(),
    };
    proto::Tbinfo {
        id,
        fsm: proto::Tbfsm {
            system_no: 0,
            current_node: 0,
            cache: vec![proto::Tbfsmcache::default()],
            priority_fsm: Vec::new(),
            tarot_selects: Vec::new(),
        },
        round: proto::Tbround {
            round: 1,
            in_temp: 0,
            temp_round: 0,
        },
        res: proto::Tbres {
            attrs: attrs
                .into_iter()
                .map(|(key, value)| proto::Kvdata { key, value })
                .collect(),
            resource: resources
                .into_iter()
                .map(|(key, value)| proto::Kvdata { key, value })
                .collect(),
        },
        talent: proto::Tbtalent {
            talents: Vec::new(),
        },
        plan: proto::Tbplan {
            plan_upgrade: Vec::new(),
        },
        site: proto::Tbsite {
            characters: Vec::new(),
            work_counter: Vec::new(),
            works: Vec::new(),
            event_counter: Vec::new(),
        },
        evaluations: Vec::new(),
        name: String::new(),
        favor_lv: 0,
        benefit: proto::Tbbenefit {
            actives: Vec::new(),
        },
        difficulty,
        eval_fail: 0,
        display: proto::Tbdisplay {
            benefit_display: Vec::new(),
            dollar_num_display: Vec::new(),
            counter: Vec::new(),
        },
    }
}

pub(crate) fn initial_character(
    id: u32,
    difficulty: u32,
    ng_plus_count: u32,
) -> NewEducateCharacter {
    NewEducateCharacter {
        tb: initial_tb(id, difficulty).encode_to_vec(),
        permanent: proto::Tbpermanent {
            ng_plus_count,
            polaroids: Vec::new(),
            endings: Vec::new(),
            active_endings: Vec::new(),
            tarot_archive: Vec::new(),
            max_round: 0,
        }
        .encode_to_vec(),
        extra_drop_round: 0,
        map_round: 0,
        map_ship_levels: BTreeMap::new(),
        map_pending: Vec::new(),
        map_bonus_pending: Vec::new(),
        seen_chats: Vec::new(),
        endings: Vec::new(),
        finished_endings: Vec::new(),
        assessment_bonus: Vec::new(),
        best_attr_sum: 0,
    }
}

pub fn request(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29001,
) -> Option<proto::Sc29002> {
    if !CHARACTER_IDS.contains(&request.id) {
        return Some(proto::Sc29002 {
            result: INVALID,
            tb: proto::Tbinfo::default(),
            permanent: proto::Tbpermanent::default(),
        });
    }
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let state = doc.new_educate.get_or_insert_with(Default::default);
        if !state.valid() || state.characters.len() > MAX_CHARACTERS {
            return Err(());
        }
        state
            .characters
            .entry(request.id)
            .or_insert_with(|| initial_character(request.id, 0, 1));
        let character = state.characters.get_mut(&request.id).ok_or(())?;
        let mut tb = decode_tb(&character.tb).ok_or(())?;
        let permanent = decode_permanent(&character.permanent).ok_or(())?;
        let mut repaired = super::new_map_and_interactions::repair_closed_map(&mut tb);
        if repaired {
            character.map_pending.clear();
            character.map_bonus_pending.clear();
        }
        repaired |= super::new_choices::repair_talent_offer(&mut tb);
        if character.map_round == 0 && !tb.fsm.cache[0].cache_site.is_empty() {
            character.map_round = tb.round.round;
            repaired = true;
        }
        if tb.fsm.system_no == ASSESS_SYSTEM && tb.fsm.cache[0].cache_eval.is_empty() {
            let finished = !has_assessment(ctx.gamedata, &tb)
                || tb.evaluations.iter().any(|rank| rank.key == tb.round.round);
            tb.fsm.cache[0].cache_eval.push(proto::Tbfsmcacheeval {
                is_finished: u32::from(finished),
            });
            repaired = true;
        }
        if repaired {
            character.tb = tb.encode_to_vec();
        }
        Ok((tb, permanent))
    })?;
    match result {
        Ok((tb, permanent)) => Some(proto::Sc29002 {
            result: 0,
            tb,
            permanent,
        }),
        _ => Some(proto::Sc29002 {
            result: INVALID,
            tb: proto::Tbinfo::default(),
            permanent: proto::Tbpermanent::default(),
        }),
    }
}

pub fn get_endings(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29003,
) -> Option<proto::Sc29004> {
    if !CHARACTER_IDS.contains(&request.id) {
        return Some(proto::Sc29004 {
            result: INVALID,
            endings: Vec::new(),
        });
    }
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        let tb = decode_tb(&character.tb).ok_or(())?;
        if tb.round.round != super::new_rules::last_round(ctx.gamedata, &tb)
            || tb.round.temp_round != 0
        {
            return Err(());
        }
        if tb.fsm.system_no == 8
            && let Some(state) = tb
                .fsm
                .cache
                .first()
                .and_then(|cache| cache.cache_end.first())
            && !state.ends.is_empty()
        {
            return Ok(state.ends.clone());
        }
        if ctx.gamedata.is_some()
            && (tb.fsm.system_no != ASSESS_SYSTEM
                || tb.fsm.current_node != 0
                || !assessment_finished(ctx.gamedata, &tb))
        {
            return Err(());
        }
        let mut endings = ctx.gamedata.map_or_else(Vec::new, |data| {
            data.child2_ending
                .iter()
                .filter_map(|(&id, row)| {
                    (super::new_rules::field(row, "character") == Some(tb.id)
                        && super::new_rules::matches(data, &tb, &row["condition"]))
                    .then_some(id)
                })
                .collect()
        });
        if endings.is_empty() {
            endings.push(ending_ids(request.id)[0]);
        }
        character.endings = endings.clone();
        let mut permanent = decode_permanent(&character.permanent).ok_or(())?;
        for id in &endings {
            if !permanent.endings.contains(id) {
                permanent.endings.push(*id);
            }
        }
        character.permanent = permanent.encode_to_vec();
        let mut tb = tb;
        tb.fsm.system_no = 8;
        tb.fsm.current_node = 0;
        tb.fsm.cache[0].cache_end = vec![proto::Tbfsmcacheend {
            ends: endings.clone(),
            select: 0,
        }];
        character.tb = tb.encode_to_vec();
        Ok(endings)
    })?;
    match result {
        Ok(endings) => Some(proto::Sc29004 { result: 0, endings }),
        _ => Some(proto::Sc29004 {
            result: INVALID,
            endings: Vec::new(),
        }),
    }
}

pub fn select_ending(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29005,
) -> Option<proto::Sc29006> {
    if ending_character(request.ending_id) != Some(request.id) {
        return Some(proto::Sc29006 { result: INVALID });
    }
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        if !character.endings.contains(&request.ending_id) {
            return Err(());
        }
        let mut tb = decode_tb(&character.tb).ok_or(())?;
        let mut permanent = decode_permanent(&character.permanent).ok_or(())?;
        let cache = tb.fsm.cache.first_mut().ok_or(())?;
        let state = cache.cache_end.first_mut().ok_or(())?;
        if state.select == request.ending_id {
            return Ok(());
        }
        if state.select != 0 || !state.ends.contains(&request.ending_id) {
            return Err(());
        }
        state.select = request.ending_id;
        tb.fsm.system_no = 8;
        if !permanent.active_endings.contains(&request.ending_id) {
            permanent.active_endings.push(request.ending_id);
        }
        if !character.finished_endings.contains(&request.ending_id) {
            character.finished_endings.push(request.ending_id);
        }
        character.tb = tb.encode_to_vec();
        character.permanent = permanent.encode_to_vec();
        Ok(())
    })?;
    Some(proto::Sc29006 {
        result: if matches!(result, Ok(())) { 0 } else { INVALID },
    })
}

pub fn reset(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29007,
) -> Option<proto::Sc29008> {
    let invalid = || proto::Sc29008 {
        result: INVALID,
        tb: initial_tb(1, 0),
    };
    if !CHARACTER_IDS.contains(&request.id)
        || request.difficulty > 1
        || (request.id == 1 && request.difficulty == 1)
    {
        return Some(invalid());
    }
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        if character.finished_endings.is_empty() {
            return Err(());
        }
        if request.difficulty == 1 && character.finished_endings.is_empty() {
            return Err(());
        }
        let permanent = decode_permanent(&character.permanent).ok_or(())?;
        let next_count = permanent.ng_plus_count.saturating_add(1).max(1);
        let new = initial_character(request.id, request.difficulty, next_count);
        character.tb = new.tb.clone();
        character.map_round = 0;
        character.map_ship_levels.clear();
        character.map_pending.clear();
        character.map_bonus_pending.clear();
        character.permanent = proto::Tbpermanent {
            ng_plus_count: next_count,
            polaroids: permanent.polaroids,
            endings: permanent.endings,
            active_endings: permanent.active_endings,
            tarot_archive: permanent.tarot_archive,
            max_round: permanent.max_round,
        }
        .encode_to_vec();
        character.endings.clear();
        character.seen_chats.clear();
        decode_tb(&character.tb).ok_or(())
    })?;
    match result {
        Ok(tb) => Some(proto::Sc29008 { result: 0, tb }),
        _ => Some(invalid()),
    }
}

fn ending_ids(id: u32) -> &'static [u32] {
    match id {
        1 => &OCEANA_ENDINGS,
        2 => &EXPLORER_ENDINGS,
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        network::router::FixedClock,
        player::{commander_lookup::AuthenticatedProfile, state::PlayerState},
    };
    use std::{
        fs,
        path::PathBuf,
        sync::atomic::{AtomicUsize, Ordering},
    };

    struct TempDir(PathBuf);
    impl TempDir {
        fn new() -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let path = std::env::temp_dir().join(format!(
                "new-educate-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }
    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn set_call_accepts_and_persists_the_japanese_default() {
        let temp = TempDir::new();
        let path = temp.0.join("state.json");
        fs::write(&path, r#"{"region":"JP","account_id":77,"commander_id":77,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined"}"#).unwrap();
        let player = PlayerState::load(
            &path,
            crate::login::Region::Jp,
            AuthenticatedProfile {
                account_id: 77,
                commander_id: 77,
                level: 1,
            },
            &Default::default(),
        )
        .unwrap();
        let context = crate::network::router::Ctx {
            player_state: Some(&player),
            grant: None,
            snapshot: None,
            gamedata: None,
            clock: &FixedClock(100),
        };
        let commander = crate::network::router::Commander(77);
        let load = || request(&context, commander, proto::Cs29001 { id: 2 }).unwrap();

        assert!(load().tb.name.is_empty());
        let result = set_call(
            &context,
            commander,
            proto::Cs29009 {
                id: 2,
                name: "指揮官".to_owned(),
            },
        )
        .unwrap();
        assert_eq!(result.result, 0);
        assert_eq!(load().tb.name, "指揮官");
    }

    #[test]
    fn client_packets_persist_lua_compatible_state() {
        let temp = TempDir::new();
        let path = temp.0.join("state.json");
        fs::write(&path, r#"{"region":"JP","account_id":77,"commander_id":77,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined"}"#).unwrap();
        let player = PlayerState::load(
            &path,
            crate::login::Region::Jp,
            AuthenticatedProfile {
                account_id: 77,
                commander_id: 77,
                level: 1,
            },
            &std::collections::BTreeSet::new(),
        )
        .unwrap();
        let clock = FixedClock(100);
        let context = crate::network::router::Ctx {
            player_state: Some(&player),
            grant: None,
            snapshot: None,
            gamedata: None,
            clock: &clock,
        };
        let commander = crate::network::router::Commander(77);
        let loaded = request(&context, commander, proto::Cs29001 { id: 1 });
        assert_eq!(loaded.as_ref().map(|response| response.result), Some(0));
        assert!(
            player
                .write(Some(77), |doc| {
                    let character = doc
                        .new_educate
                        .as_mut()
                        .unwrap()
                        .characters
                        .get_mut(&1)
                        .unwrap();
                    let mut tb = decode_tb(&character.tb).unwrap();
                    tb.round.round = 20;
                    character.tb = tb.encode_to_vec();
                    Ok::<_, ()>(())
                })
                .unwrap()
                .is_ok()
        );
        let loaded = get_endings(&context, commander, proto::Cs29003 { id: 1 });
        assert_eq!(loaded.as_ref().map(|response| response.result), Some(0));
        assert_eq!(
            loaded.map(|response| response.endings),
            Some(vec![OCEANA_ENDINGS[0]])
        );
        assert_eq!(
            select_ending(
                &context,
                commander,
                proto::Cs29005 {
                    id: 1,
                    ending_id: 1
                }
            )
            .map(|response| response.result),
            Some(0)
        );
        let reset = reset(
            &context,
            commander,
            proto::Cs29007 {
                id: 1,
                difficulty: 0,
            },
        )
        .unwrap();
        assert_eq!(reset.result, 0);
        assert_eq!(reset.tb.round.round, 1);
        assert_eq!(
            set_call(
                &context,
                commander,
                proto::Cs29009 {
                    id: 1,
                    name: "TestName".to_owned(),
                }
            )
            .map(|response| response.result),
            Some(0)
        );
        assert!(
            player
                .write(Some(77), |doc| {
                    let character = doc
                        .new_educate
                        .as_mut()
                        .unwrap()
                        .characters
                        .get_mut(&1)
                        .unwrap();
                    let mut tb = decode_tb(&character.tb).unwrap();
                    tb.round.round = 20;
                    for attribute in &mut tb.res.attrs {
                        if (101..=104).contains(&attribute.key) {
                            attribute.value = 1000;
                        }
                    }
                    character.tb = tb.encode_to_vec();
                    Ok::<_, ()>(())
                })
                .unwrap()
                .is_ok()
        );
        assert_eq!(
            main_event(&context, commander, proto::Cs29011 { id: 1 })
                .map(|response| (response.result, response.first_node)),
            Some((0, 462))
        );
        assert!(
            player
                .write(Some(77), |doc| {
                    let character = doc
                        .new_educate
                        .as_mut()
                        .unwrap()
                        .characters
                        .get_mut(&1)
                        .unwrap();
                    let mut tb = decode_tb(&character.tb).unwrap();
                    tb.fsm.system_no = ASSESS_SYSTEM;
                    character.tb = tb.encode_to_vec();
                    Ok::<_, ()>(())
                })
                .unwrap()
                .is_ok()
        );
        assert_eq!(
            assess(&context, commander, proto::Cs29013 { id: 1, rank: 3 })
                .map(|response| (response.result, response.first_node)),
            Some((INVALID, EMPTY_NODE))
        );
        assert_eq!(
            assess(&context, commander, proto::Cs29013 { id: 1, rank: 4 })
                .map(|response| (response.result, response.first_node)),
            Some((0, 31037))
        );
        assert_eq!(
            get_topics(&context, commander, proto::Cs29015 { id: 1 })
                .map(|response| (response.result, response.chats)),
            Some((0, Vec::new()))
        );
        let saved = match player.write(Some(77), |doc| {
            let character = doc
                .new_educate
                .as_ref()
                .unwrap()
                .characters
                .get(&1)
                .unwrap();
            let tb = decode_tb(&character.tb).unwrap();
            Ok::<_, ()>((tb.name, tb.evaluations, tb.fsm))
        }) {
            Some(Ok(value)) => value,
            _ => panic!(),
        };
        assert_eq!(saved.0, "TestName");
        assert_eq!(saved.1, vec![proto::Kvdata { key: 20, value: 4 }]);
        assert_eq!(saved.2.system_no, TOPIC_SYSTEM);
        assert_eq!(saved.2.cache[0].cache_chat[0].finished, 1);
    }
}
