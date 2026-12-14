use crate::{
    network::router::{Commander, Ctx},
    player::document::{
        Meowfficer, MeowfficerBox, MeowfficerHome, MeowfficerHomeSlot, MeowfficerPreset,
        MeowfficerState,
    },
    proto::{
        Commanderboxinfo, Commanderhomeslot, Commanderinfo, Commandersinfo, Presetfleet, Sc25039,
    },
};
use prost::Message;
use std::collections::BTreeSet;

pub const COMMANDER_BOX_COUNT: usize = 10;
pub const COMMANDER_HOME_NUMBER: usize = 8;
pub const COMMANDER_PRESET_COUNT: usize = 3;
pub const MAX_COMMANDERS: usize = 400;

pub fn validate(state: &MeowfficerState) -> bool {
    if state.commanders.len() > MAX_COMMANDERS
        || state.boxes.len() > COMMANDER_BOX_COUNT
        || state.presets.len() > COMMANDER_PRESET_COUNT
        || state.commanders.iter().any(|(id, cat)| {
            *id == 0
                || cat.template_id == 0
                || cat.is_locked > 1
                || cat.name.len() > 80
                || cat.ability.len() > 16
                || cat.ability_origin.len() > 16
                || cat.talent_choices.len() > 4
                || cat.skill.len() > 16
        })
    {
        return false;
    }
    let mut box_ids = BTreeSet::new();
    if state.boxes.iter().any(|item| {
        item.id == 0
            || item.id as usize > COMMANDER_BOX_COUNT
            || item.selected_template == Some(0)
            || !box_ids.insert(item.id)
    }) {
        return false;
    }
    let mut preset_ids = BTreeSet::new();
    if state.presets.iter().any(|preset| {
        let mut cats = BTreeSet::new();
        preset.id == 0
            || preset.id as usize > COMMANDER_PRESET_COUNT
            || !preset_ids.insert(preset.id)
            || preset.name.len() > 64
            || preset.commander_ids.len() > 2
            || preset
                .commander_ids
                .iter()
                .any(|id| *id != 0 && (!state.commanders.contains_key(id) || !cats.insert(*id)))
    }) {
        return false;
    }
    state.home.as_ref().is_none_or(|home| {
        home.slots.len() == COMMANDER_HOME_NUMBER
            && home.slots.iter().enumerate().all(|(index, slot)| {
                slot.id == index as u32 + 1
                    && (slot.commander_id == 0 || state.commanders.contains_key(&slot.commander_id))
            })
    })
}

pub(crate) fn login_packet(state: &MeowfficerState) -> crate::proto::Sc25001 {
    crate::proto::Sc25001 {
        commanders: state
            .commanders
            .iter()
            .map(|(id, cat)| crate::meowfficer::overview::commander_info(*id, cat))
            .collect(),
        r#box: state
            .boxes
            .iter()
            .map(crate::meowfficer::overview::box_info)
            .collect(),
        usage_count: state.usage_count,
        presets: state
            .presets
            .iter()
            .map(crate::meowfficer::overview::preset_info)
            .collect(),
    }
}

pub fn commander_info(id: u32, cat: &Meowfficer) -> Commanderinfo {
    Commanderinfo {
        id,
        template_id: cat.template_id,
        level: cat.level,
        exp: cat.exp,
        is_locked: cat.is_locked,
        ability: cat.ability.clone(),
        ability_origin: cat.ability_origin.clone(),
        ability_time: cat.ability_time,
        skill: cat
            .skill
            .iter()
            .map(|skill| crate::proto::Skillinfo {
                id: skill.id,
                exp: skill.exp,
            })
            .collect(),
        used_pt: cat.used_pt,
        name: cat.name.clone(),
        rename_time: cat.rename_time,
        home_clean_time: cat.home_clean_time,
        home_play_time: cat.home_play_time,
        home_feed_time: cat.home_feed_time,
    }
}

pub fn box_info(item: &MeowfficerBox) -> Commanderboxinfo {
    Commanderboxinfo {
        id: item.id,
        pool_id: item.pool_id,
        finish_time: item.finish_time,
        begin_time: item.begin_time,
    }
}

fn box_list(state: &MeowfficerState) -> Vec<Commanderboxinfo> {
    (1..=COMMANDER_BOX_COUNT as u32)
        .map(|id| {
            state.boxes.iter().find(|item| item.id == id).map_or(
                Commanderboxinfo {
                    id,
                    ..Default::default()
                },
                box_info,
            )
        })
        .collect()
}

pub fn push_for(commanders: &[(u32, Meowfficer)]) -> Sc25039 {
    Sc25039 {
        commander_list: commanders
            .iter()
            .map(|(id, cat)| commander_info(*id, cat))
            .collect(),
    }
}

pub fn home_response(_request_type: u32, home: Option<&MeowfficerHome>) -> crate::proto::Sc25027 {
    let slots: Vec<Commanderhomeslot> = home
        .map(|home| home.slots.as_slice())
        .unwrap_or(&[])
        .iter()
        .map(home_slot)
        .collect();
    let missing = (slots.len()..COMMANDER_HOME_NUMBER).map(|index| {
        home_slot(&MeowfficerHomeSlot {
            id: index as u32 + 1,
            ..MeowfficerHomeSlot::default()
        })
    });
    let mut slots = slots;
    slots.extend(missing);
    let (level, exp, clean) = home.map_or((0, 0, 0), |home| (home.level, home.exp, home.clean));
    crate::proto::Sc25027 {
        level,
        exp,
        slots,
        clean,
    }
}

fn home_slot(slot: &MeowfficerHomeSlot) -> Commanderhomeslot {
    Commanderhomeslot {
        id: slot.id,
        op_flag: slot.op_flag,
        exp_time: slot.exp_time,
        commander_id: slot.commander_id,
        style: slot.style,
        commander_level: slot.commander_level,
        commander_exp: slot.commander_exp,
        cache_exp: slot.cache_exp,
    }
}

pub fn preset_info(preset: &MeowfficerPreset) -> Presetfleet {
    Presetfleet {
        id: preset.id,
        commandersid: preset
            .commander_ids
            .iter()
            .enumerate()
            .filter(|(_, id)| **id != 0)
            .map(|(pos, id)| Commandersinfo {
                pos: pos as u32 + 1,
                id: *id,
            })
            .collect(),
        name: preset.name.clone(),
    }
}

pub fn state(ctx: &Ctx<'_>, commander: Commander) -> Option<MeowfficerState> {
    let saved = ctx
        .player_state?
        .read(Some(commander.0), |document| document.meowfficer.clone())?;
    match saved {
        Some(state) => Some(state),
        None => Some(crate::meowfficer::build::initial_state(
            crate::proto::Sc25001::decode(ctx.snapshot?.payload(25001)?).ok()?,
        )),
    }
}

pub fn home_route(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: crate::proto::Cs25026,
) -> Option<crate::proto::Sc25027> {
    let base = state(ctx, commander)?;
    let templates: Vec<_> = ctx
        .gamedata
        .into_iter()
        .flat_map(|data| data.commander_templates())
        .cloned()
        .collect();
    let now = ctx.clock.unix_seconds();
    ctx.player_state?
        .write(Some(commander.0), |doc| {
            let is_new = doc.meowfficer.is_none();
            let state = doc.meowfficer.get_or_insert(base);
            if is_new || state.home.is_some() {
                crate::meowfficer::operation::refresh(state, now, &doc.region);
            }
            crate::meowfficer::placement::settle(state, &templates, now);
            Ok::<_, ()>(home_response(request.r#type, state.home.as_ref()))
        })?
        .ok()
}

pub fn boxes_route(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: crate::proto::Cs25034,
) -> Option<crate::proto::Sc25035> {
    if request.r#type != 0 {
        return None;
    }
    let state = state(ctx, commander)?;
    Some(crate::proto::Sc25035 {
        box_list: box_list(&state),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::document::{Meowfficer, MeowfficerBox, MeowfficerHome, MeowfficerHomeSlot};

    #[test]
    fn refresh_boxes_preserves_empty_slots_and_order() {
        let state = MeowfficerState {
            boxes: vec![MeowfficerBox {
                id: 3,
                pool_id: 7,
                finish_time: 30,
                ..Default::default()
            }],
            ..Default::default()
        };
        let restored: MeowfficerState =
            serde_json::from_slice(&serde_json::to_vec(&state).unwrap()).unwrap();
        let boxes = box_list(&restored);
        assert_eq!(boxes.len(), COMMANDER_BOX_COUNT);
        assert_eq!((boxes[0].id, boxes[0].finish_time), (1, 0));
        assert_eq!(
            (boxes[2].id, boxes[2].pool_id, boxes[2].finish_time),
            (3, 7, 30)
        );
        assert_eq!(boxes[9].id, 10);
    }

    #[test]
    fn state_limits_accept_boundary_and_reject_overages() {
        let mut state = MeowfficerState::default();
        for id in 1..=MAX_COMMANDERS as u32 {
            state.commanders.insert(
                id,
                Meowfficer {
                    template_id: 1,
                    ..Meowfficer::default()
                },
            );
        }
        for id in 1..=COMMANDER_BOX_COUNT as u32 {
            state.boxes.push(MeowfficerBox {
                id,
                ..MeowfficerBox::default()
            });
        }
        state.home = Some(MeowfficerHome {
            slots: (1..=COMMANDER_HOME_NUMBER as u32)
                .map(|id| MeowfficerHomeSlot {
                    id,
                    ..MeowfficerHomeSlot::default()
                })
                .collect(),
            ..MeowfficerHome::default()
        });
        assert!(validate(&state));
        state.commanders.insert(
            MAX_COMMANDERS as u32 + 1,
            Meowfficer {
                template_id: 1,
                ..Meowfficer::default()
            },
        );
        assert!(!validate(&state));
        state.commanders.remove(&(MAX_COMMANDERS as u32 + 1));
        state.boxes.push(MeowfficerBox {
            id: 1,
            ..MeowfficerBox::default()
        });
        assert!(!validate(&state));
    }

    #[test]
    fn empty_home_returns_eight_required_slots() {
        let response = home_response(0, None);
        assert_eq!((response.level, response.exp, response.clean), (0, 0, 0));
        assert_eq!(response.slots.len(), COMMANDER_HOME_NUMBER);
        assert!(response.slots.iter().enumerate().all(|(index, slot)| {
            slot.id == index as u32 + 1
                && slot.op_flag == 0
                && slot.exp_time == 0
                && slot.commander_id == 0
                && slot.style == 0
                && slot.cache_exp == 0
        }));
    }
}
