use crate::{packet::Packet, proto};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

const MAX_ENTRIES: usize = 100_000;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LoveLetterState {
    pub medals: BTreeMap<u32, Medal>,
    pub letters: BTreeMap<u32, Vec<u32>>,
    pub converted_letters: BTreeMap<u32, Vec<u32>>,
    pub converted: Vec<ConvertedItem>,
    pub rewarded: BTreeSet<u32>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Medal {
    pub exp: u32,
    pub level: u32,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConvertedItem {
    pub item_id: u32,
    pub group_id: u32,
    pub year: u32,
}

impl LoveLetterState {
    pub fn valid(&self) -> bool {
        self.medals.len() <= MAX_ENTRIES
            && self.rewarded.len() <= MAX_ENTRIES
            && self.converted.len() <= MAX_ENTRIES
            && self.medals.keys().all(|id| *id != 0)
            && self.rewarded.iter().all(|id| *id != 0)
            && self
                .converted
                .iter()
                .all(|item| item.item_id != 0 && item.year != 0)
            && [&self.letters, &self.converted_letters]
                .iter()
                .all(|groups| {
                    groups.len() <= MAX_ENTRIES
                        && groups.iter().all(|(group, ids)| {
                            *group != 0 && ids.len() <= MAX_ENTRIES && ids.iter().all(|id| *id != 0)
                        })
                })
    }

    fn snapshot(&self) -> proto::Sc12407 {
        let groups = |data: &BTreeMap<u32, Vec<u32>>| {
            data.iter()
                .map(|(&group_id, ids)| proto::PtShipLoveLetter {
                    group_id,
                    letter_id_list: ids.clone(),
                })
                .collect()
        };
        let mut unlocked = self.letters.clone();
        for (&group, gifts) in &self.converted_letters {
            unlocked.entry(group).or_default().extend_from_slice(gifts);
        }
        proto::Sc12407 {
            converted_list: self
                .converted
                .iter()
                .map(|item| proto::PtOldLoverItem {
                    item_id: item.item_id,
                    group_id: item.group_id,
                    year: item.year,
                })
                .collect(),
            rewarded_list: self.rewarded.iter().copied().collect(),
            medal_list: self
                .medals
                .iter()
                .map(|(&group_id, medal)| proto::PtLoveLetterMedal {
                    group_id,
                    exp: medal.exp,
                    level: medal.level,
                })
                .collect(),
            letter_list: groups(&unlocked),
            converted_letter_list: groups(&self.converted_letters),
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Character {
    pub(crate) exp_up: u32,
    pub(crate) exp_upper_limit: u32,
    #[serde(default, deserialize_with = "crate::player::gamedata::numbered_values")]
    pub(crate) relate_group_id: Vec<u32>,
}

pub struct LoveLetterLevelUp;

impl Packet for LoveLetterLevelUp {
    const REQUEST: u16 = 12_408;
    const RESPONSE: u16 = 12_409;
    type Request = proto::Cs12408;
    type Response = proto::Sc12409;
}

fn next_level(medal: &Medal, character: &Character) -> Option<u32> {
    if character.exp_up == 0 || medal.exp > character.exp_upper_limit {
        return None;
    }
    let next = medal.exp / character.exp_up;
    (next > medal.level).then_some(next)
}

pub fn level_up(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs12408,
) -> Option<proto::Sc12409> {
    let state = ctx.player_state?;
    let config = ctx.gamedata?;
    let Some(character) = config.love_letter_characters.get(&request.group_id) else {
        return Some(proto::Sc12409 { ret: 1 });
    };
    let result = state.write(Some(commander.0), |doc| {
        let medal = doc
            .love_letter
            .as_mut()
            .and_then(|state| state.medals.get_mut(&request.group_id))
            .ok_or(())?;
        medal.level = next_level(medal, character).ok_or(())?;
        Ok::<_, ()>(())
    })?;
    Some(proto::Sc12409 {
        ret: u32::from(result.is_err()),
    })
}

pub struct LoveLetterData;

impl Packet for LoveLetterData {
    const REQUEST: u16 = 12_406;
    const RESPONSE: u16 = 12_407;
    type Request = proto::Cs12406;
    type Response = proto::Sc12407;
}

pub fn route(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs12406,
) -> Option<proto::Sc12407> {
    if request.r#type != 0 {
        return None;
    }
    match ctx.player_state {
        Some(state) => state.read(Some(commander.0), |doc| {
            doc.love_letter
                .as_ref()
                .map_or_else(proto::Sc12407::default, LoveLetterState::snapshot)
        }),
        None => Some(proto::Sc12407::default()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_up_uses_configured_threshold_and_all_available_exp() {
        let character = Character {
            exp_up: 200,
            exp_upper_limit: 12000,
            relate_group_id: Vec::new(),
        };
        assert_eq!(
            next_level(&Medal { exp: 599, level: 1 }, &character),
            Some(2)
        );
        assert_eq!(next_level(&Medal { exp: 399, level: 1 }, &character), None);
        assert_eq!(
            next_level(
                &Medal {
                    exp: 12001,
                    level: 1
                },
                &character
            ),
            None
        );
    }

    #[test]
    fn snapshot_includes_all_saved_fields_and_preserves_letter_multiplicity() {
        let mut state = LoveLetterState::default();
        state.medals.insert(42, Medal { exp: 100, level: 2 });
        state.letters.insert(42, vec![7, 7]);
        state.converted_letters.insert(42, vec![7]);
        state.converted.push(ConvertedItem {
            item_id: 10,
            group_id: 42,
            year: 2025,
        });
        state.rewarded.insert(3);
        assert!(state.valid());
        let data = state.snapshot();
        assert_eq!(data.medal_list[0].exp, 100);
        assert_eq!(data.letter_list[0].letter_id_list, vec![7, 7, 7]);
        assert_eq!(data.converted_letter_list[0].letter_id_list, vec![7]);
        assert_eq!(data.converted_list[0].year, 2025);
        assert_eq!(data.rewarded_list, vec![3]);
        state.letters.insert(0, vec![7]);
        assert!(!state.valid());
    }

    #[test]
    fn default_snapshot_is_empty_and_only_type_zero_is_supported() {
        let response = route(
            &crate::network::router::Ctx {
                player_state: None,
                grant: None,
                snapshot: None,
                gamedata: None,
                clock: &crate::network::router::FixedClock(0),
            },
            crate::network::router::Commander(1),
            proto::Cs12406 { r#type: 0 },
        )
        .unwrap();
        assert!(response.converted_list.is_empty());
        assert!(response.rewarded_list.is_empty());
        assert!(response.medal_list.is_empty());
        assert!(response.letter_list.is_empty());
        assert!(response.converted_letter_list.is_empty());
        for r#type in [1, u32::MAX] {
            assert!(
                route(
                    &crate::network::router::Ctx {
                        player_state: None,
                        grant: None,
                        snapshot: None,
                        gamedata: None,
                        clock: &crate::network::router::FixedClock(0),
                    },
                    crate::network::router::Commander(1),
                    proto::Cs12406 { r#type },
                )
                .is_none()
            );
        }
    }

    #[test]
    fn gifts_appear_as_opened_and_replacing_gifts_keeps_manual_unlocks() {
        let mut state = LoveLetterState {
            letters: BTreeMap::from([(42, vec![1, 2])]),
            converted_letters: BTreeMap::from([(42, vec![2, 3]), (43, vec![4])]),
            ..Default::default()
        };
        let saved: LoveLetterState =
            serde_json::from_slice(&serde_json::to_vec(&state).unwrap()).unwrap();
        let list = saved.snapshot().letter_list;
        assert_eq!(list[0].letter_id_list, [1, 2, 2, 3]);
        assert_eq!(list[1].letter_id_list, [4]);
        state.converted_letters = BTreeMap::from([(42, vec![5])]);
        let list = state.snapshot().letter_list;
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].letter_id_list, [1, 2, 5]);
    }
}
