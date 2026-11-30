use crate::{
    login::roster::Roster,
    network::router::{Commander, Ctx},
    proto::{Cs11009, Cs11011, Kvdata, Sc11003, Sc11010, Sc11012},
    wire::{WireField, WireMessage, WireValue},
};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

const SECRETARY_LIMIT: usize = 5;
const MANIFESTO_MAX_BYTES: usize = 4096;
const STORY_LIMIT: usize = 4096;
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MainTutorialState {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manifesto: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub secretaries: Vec<Secretary>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub stories: BTreeSet<u32>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Secretary {
    pub ship_id: u32,
    pub phantom_id: u32,
}

impl MainTutorialState {
    pub fn valid(&self) -> bool {
        self.manifesto
            .as_ref()
            .is_none_or(|value| value.len() <= MANIFESTO_MAX_BYTES)
            && self.secretaries.len() <= SECRETARY_LIMIT
            && self.secretaries.iter().all(|v| v.ship_id != 0)
            && self
                .secretaries
                .iter()
                .map(|v| (v.ship_id, v.phantom_id))
                .collect::<BTreeSet<_>>()
                .len()
                == self.secretaries.len()
            && self.stories.len() <= STORY_LIMIT
            && !self.stories.contains(&0)
    }
}

fn save<T>(
    ctx: &Ctx<'_>,
    commander: Commander,
    update: impl FnOnce(&mut MainTutorialState) -> T,
) -> Option<T> {
    let state = ctx.player_state?;
    state
        .write(Some(commander.0), |doc| {
            let progress = doc
                .main_tutorial
                .get_or_insert_with(MainTutorialState::default);
            let result = update(progress);
            if !progress.valid() {
                return Err(());
            }
            Ok(result)
        })?
        .ok()
}

pub fn manifesto(ctx: &Ctx<'_>, commander: Commander, request: Cs11009) -> Option<Sc11010> {
    let result = if request.adv.len() > MANIFESTO_MAX_BYTES {
        1
    } else if save(ctx, commander, |progress| {
        progress.manifesto = Some(request.adv);
    })
    .is_some()
    {
        0
    } else {
        1
    };
    Some(Sc11010 { result })
}

pub fn secretaries(ctx: &Ctx<'_>, commander: Commander, request: Cs11011) -> Option<Sc11012> {
    let Some(snapshot) = ctx.snapshot else {
        return Some(Sc11012 { result: 1 });
    };
    if snapshot.authenticated_profile(commander.0).is_none() {
        return Some(Sc11012 { result: 1 });
    }
    let document = ctx.player_state?.read(Some(commander.0), Clone::clone)?;
    let candidates = request.character;
    let is_valid = !candidates.is_empty()
        && candidates.len() <= SECRETARY_LIMIT
        && candidates.iter().all(|candidate| candidate.key != 0)
        && candidates
            .iter()
            .map(|candidate| (candidate.key, candidate.value))
            .collect::<BTreeSet<_>>()
            .len()
            == candidates.len();
    if !is_valid {
        return Some(Sc11012 { result: 1 });
    }
    let roster = Roster::new(snapshot, ctx.grant, &document);
    let valid_ownership = candidates.iter().all(|candidate| {
        roster
            .ship(candidate.key)
            .is_some_and(|ship| ship.owned_phantoms.contains(&candidate.value))
    });
    if !valid_ownership {
        return Some(Sc11012 { result: 1 });
    }
    let saved = save(ctx, commander, |progress| {
        progress.secretaries = candidates
            .into_iter()
            .map(|candidate| Secretary {
                ship_id: candidate.key,
                phantom_id: candidate.value,
            })
            .collect();
    });
    Some(Sc11012 {
        result: if saved.is_some() { 0 } else { 1 },
    })
}

pub fn project(payload: &[u8], progress: &MainTutorialState) -> Option<Vec<u8>> {
    let mut wire = WireMessage::parse(payload)?;
    if let Some(manifesto) = &progress.manifesto {
        wire.set_length_delimited(8, manifesto.as_bytes().to_vec());
    }
    if !progress.secretaries.is_empty() {
        wire.fields.retain(|field| field.tag != 9);
        wire.fields
            .extend(progress.secretaries.iter().map(|secretary| {
                let pair = Kvdata {
                    key: secretary.ship_id,
                    value: secretary.phantom_id,
                };
                WireField {
                    tag: 9,
                    value: WireValue::LengthDelimited(pair.encode_to_vec()),
                }
            }));
    }
    if !progress.stories.is_empty() {
        let existing: BTreeSet<u32> = Sc11003::decode(payload)
            .ok()?
            .story_list
            .into_iter()
            .collect();
        wire.fields.extend(
            progress
                .stories
                .difference(&existing)
                .map(|story| WireField {
                    tag: 25,
                    value: WireValue::Varint(u64::from(*story)),
                }),
        );
    }
    Some(wire.encode())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn main_tutorial_state_checks_bounds_and_duplicate_secretaries() {
        let mut state = MainTutorialState {
            manifesto: Some("hello".to_owned()),
            secretaries: vec![
                Secretary {
                    ship_id: 1001,
                    phantom_id: 0,
                },
                Secretary {
                    ship_id: 1001,
                    phantom_id: 0,
                },
            ],
            stories: BTreeSet::from([1]),
        };
        assert!(!state.valid());
        state.secretaries.pop();
        assert!(state.valid());
        state.stories.insert(0);
        assert!(!state.valid());
    }

    #[test]
    fn main_tutorial_projection_restores_profile_and_read_stories() {
        let progress = MainTutorialState {
            manifesto: Some("profile".to_owned()),
            secretaries: vec![Secretary {
                ship_id: 1001,
                phantom_id: 4,
            }],
            stories: BTreeSet::from([11, 15]),
        };
        let bytes = project(&[], &progress).unwrap();
        let wire = WireMessage::parse(&bytes).unwrap();
        assert_eq!(wire.length_delimited(8), Some(b"profile".as_slice()));
        assert_eq!(wire.repeated(9).count(), 1);
        assert_eq!(wire.repeated(25).count(), 2);
    }
}
