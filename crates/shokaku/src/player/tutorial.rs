use crate::{
    inventory::ledger::{Drop, DropKind, Inventory},
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::*,
};
use prost::Message;
use serde::{Deserialize, Serialize};
use shokaku_core::wire::{WireField, WireMessage, WireValue};
use std::collections::BTreeSet;

const MAX_STORIES: usize = 65536;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TutorialState {
    pub guide: Option<u32>,
    pub new_guide: Option<u32>,
    pub stories: BTreeSet<u32>,
}
impl TutorialState {
    pub fn valid(&self) -> bool {
        self.stories.len() <= MAX_STORIES && self.stories.iter().all(|id| *id != 0)
    }
}
pub struct Guide;
impl Packet for Guide {
    const REQUEST: u16 = 11016;
    const RESPONSE: u16 = 0;
    type Request = Cs11016;
    type Response = Cs11016;
}
pub struct Story;
impl Packet for Story {
    const REQUEST: u16 = 11017;
    const RESPONSE: u16 = 11018;
    type Request = Cs11017;
    type Response = Sc11018;
}
pub struct Stories;
impl Packet for Stories {
    const REQUEST: u16 = 11032;
    const RESPONSE: u16 = 11033;
    type Request = Cs11032;
    type Response = Sc11033;
}
pub fn guide(ctx: &Ctx<'_>, commander: Commander, req: Option<Cs11016>) {
    let Some(req) = req else { return };
    if req.r#type > 1 {
        return;
    }
    if let Some(state) = ctx.player_state {
        let _ = state.write(Some(commander.0), |doc| {
            let tutorial = doc.tutorial.get_or_insert_with(TutorialState::default);
            if req.r#type == 0 {
                tutorial.guide = Some(req.guide_index);
            } else {
                tutorial.new_guide = Some(req.guide_index);
            }
            if (req.r#type == 0 && (1..=29).contains(&req.guide_index))
                || (req.r#type == 1 && (1..=19).contains(&req.guide_index))
            {
                let guide = doc
                    .guide_progress
                    .get_or_insert_with(crate::player::guide_progress::GuideProgress::default);
                if req.r#type == 0 {
                    guide.old = Some(req.guide_index);
                } else {
                    guide.new = Some(req.guide_index);
                }
            }
            Ok::<_, ()>(())
        });
    }
}
fn save<R>(
    ctx: &Ctx<'_>,
    commander: Commander,
    ids: &[u32],
    update: impl FnOnce(&mut crate::player::document::PlayerDocument) -> Result<R, ()>,
) -> Option<R> {
    if ids.len() > MAX_STORIES || ids.contains(&0) {
        return None;
    }
    ctx.player_state?
        .write(Some(commander.0), |doc| {
            let result = update(doc)?;
            let tutorial = doc.tutorial.get_or_insert_with(TutorialState::default);
            let mut stories = tutorial.stories.clone();
            stories.extend(ids.iter().copied());
            if stories.len() > MAX_STORIES {
                return Err(());
            }
            tutorial.stories = stories;
            let main = doc
                .main_tutorial
                .get_or_insert_with(crate::player::profile_routes::MainTutorialState::default);
            main.stories.extend(ids.iter().copied());
            if !main.valid() {
                return Err(());
            }
            Ok(result)
        })?
        .ok()
}

fn story_rewards(ctx: &Ctx<'_>, id: u32) -> Result<Vec<Dropinfo>, ()> {
    let Some(row) = ctx.gamedata.and_then(|data| data.story_templates.get(&id)) else {
        return Ok(vec![]);
    };
    let rows = &row["drop_client"];
    if rows.as_str() == Some("") {
        return Ok(vec![]);
    }
    let rewards: Vec<[u32; 3]> = serde_json::from_value(rows.clone()).map_err(|_| ())?;
    Ok(rewards
        .into_iter()
        .map(|[kind, id, number]| Dropinfo {
            r#type: kind,
            id,
            number,
        })
        .collect())
}

pub fn story(ctx: &Ctx<'_>, commander: Commander, req: Cs11017) -> Option<Sc11018> {
    let id = req.story_id;
    let drops = save(ctx, commander, &[id], |doc| {
        if doc
            .tutorial
            .as_ref()
            .is_some_and(|state| state.stories.contains(&id))
            || doc
                .main_tutorial
                .as_ref()
                .is_some_and(|state| state.stories.contains(&id))
        {
            return Ok(vec![]);
        }
        let rewards = story_rewards(ctx, id)?;
        if rewards.is_empty() {
            return Ok(rewards);
        }
        let snapshot = ctx.snapshot.ok_or(())?;
        let player = snapshot.payload(11003).ok_or(())?;
        if Sc11003::decode(player)
            .map_err(|_| ())?
            .story_list
            .contains(&id)
        {
            return Ok(vec![]);
        }
        let inventory =
            Inventory::from_login(player, snapshot.payload(15001).ok_or(())?).ok_or(())?;
        let drops = rewards
            .iter()
            .map(|reward| Drop {
                kind: DropKind::from_lua(reward.r#type),
                id: reward.id,
                count: reward.number.into(),
            })
            .collect::<Vec<_>>();
        let ledger = doc.inventory.clone().unwrap_or_default();
        doc.inventory = Some(inventory.grant(&ledger, &drops).map_err(|_| ())?);
        Ok(rewards)
    });
    Some(Sc11018 {
        result: u32::from(drops.is_none()),
        drop_list: drops.unwrap_or_default(),
    })
}
pub fn stories(ctx: &Ctx<'_>, commander: Commander, req: Cs11032) -> Option<Sc11033> {
    Some(Sc11033 {
        result: u32::from(save(ctx, commander, &req.story_ids, |_| Ok(())).is_none()),
    })
}
pub fn project(payload: &[u8], state: &TutorialState) -> Option<Vec<u8>> {
    let mut wire = WireMessage::parse(payload)?;
    if let Some(index) = state.guide {
        wire.set_varint(17, index.into());
    }
    if let Some(index) = state.new_guide {
        wire.set_varint(52, index.into());
    }
    let player = <Sc11003 as prost::Message>::decode(payload).ok()?;
    let old: BTreeSet<_> = player.story_list.into_iter().collect();
    wire.fields
        .extend(state.stories.difference(&old).map(|&id| WireField {
            tag: 25,
            value: WireValue::Varint(id.into()),
        }));
    Some(wire.encode())
}

#[cfg(test)]
mod tests {
    use super::*;
    use prost::Message;
    #[test]
    fn tutorial_projection_preserves_stories_and_updates_guides() {
        let player = Sc11003 {
            guide_index: 3,
            new_guide_index: 4,
            story_list: vec![11, 12],
            ..Default::default()
        };
        let state = TutorialState {
            guide: Some(5),
            new_guide: Some(6),
            stories: [12, 13].into(),
        };
        let result =
            Sc11003::decode(project(&player.encode_to_vec(), &state).unwrap().as_slice()).unwrap();
        assert_eq!((result.guide_index, result.new_guide_index), (5, 6));
        assert_eq!(result.story_list, [11, 12, 13]);
        assert!(state.valid());
        assert!(
            !TutorialState {
                stories: [0].into(),
                ..Default::default()
            }
            .valid()
        );
    }
}

#[cfg(test)]
mod unavailable_tests {
    use super::*;
    use crate::network::router::FixedClock;

    #[test]
    fn unavailable_store_returns_failure_responses() {
        let clock = FixedClock(1);
        let ctx = Ctx {
            player_state: None,
            grant: None,
            snapshot: None,
            gamedata: None,
            clock: &clock,
        };
        assert_eq!(
            story(&ctx, Commander(1), Cs11017 { story_id: 10 })
                .unwrap()
                .result,
            1
        );
        assert_eq!(
            stories(
                &ctx,
                Commander(1),
                Cs11032 {
                    story_ids: vec![10]
                }
            )
            .unwrap()
            .result,
            1
        );
    }
}
