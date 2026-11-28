use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::*,
};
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
fn save(ctx: &Ctx<'_>, commander: Commander, ids: &[u32]) -> u32 {
    if ids.len() > MAX_STORIES || ids.contains(&0) {
        return 1;
    }
    let Some(state) = ctx.player_state else {
        return 1;
    };
    let result = state.write(Some(commander.0), |doc| {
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
        Ok::<_, ()>(())
    });
    u32::from(!matches!(result, Some(Ok(()))))
}
pub fn story(ctx: &Ctx<'_>, commander: Commander, req: Cs11017) -> Option<Sc11018> {
    Some(Sc11018 {
        result: save(ctx, commander, &[req.story_id]),
        drop_list: vec![],
    })
}
pub fn stories(ctx: &Ctx<'_>, commander: Commander, req: Cs11032) -> Option<Sc11033> {
    Some(Sc11033 {
        result: save(ctx, commander, &req.story_ids),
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
