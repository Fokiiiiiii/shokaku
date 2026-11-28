use crate::{packet::Packet, proto};
use serde::Deserialize;
use std::collections::BTreeMap;

const INVALID: u32 = 1;
const MAX_LETTERS: usize = 100_000;

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Letter {
    pub(crate) ship_group: u32,
    #[serde(default)]
    pub(crate) year: u32,
    #[serde(default, deserialize_with = "crate::player::gamedata::numbered_values")]
    pub(crate) love_item: Vec<u32>,
    #[serde(default)]
    pub(crate) content: Option<String>,
}

pub struct Unlock;
impl Packet for Unlock {
    const REQUEST: u16 = 12400;
    const RESPONSE: u16 = 12401;
    type Request = proto::Cs12400;
    type Response = proto::Sc12401;
}

fn unlock(
    state: &mut crate::mail::love_letter_data::LoveLetterState,
    config: &BTreeMap<u32, Letter>,
    id: u32,
) -> Result<(), ()> {
    let group = config.get(&id).ok_or(())?.ship_group;
    let level = state.medals.get(&group).ok_or(())?.level as usize;
    let gifts = state
        .converted_letters
        .get(&group)
        .map(Vec::as_slice)
        .unwrap_or_default();
    let mut ordered = gifts.to_vec();
    for (&letter_id, letter) in config {
        if letter.ship_group == group && !ordered.contains(&letter_id) {
            ordered.push(letter_id);
        }
    }
    let index = ordered
        .iter()
        .position(|&letter_id| letter_id == id)
        .ok_or(())?;
    let unlocked = state.letters.entry(group).or_default();
    if index >= level || unlocked.contains(&id) || unlocked.len() >= MAX_LETTERS {
        return Err(());
    }
    unlocked.push(id);
    Ok(())
}

pub fn route(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs12400,
) -> Option<proto::Sc12401> {
    let config = &ctx.gamedata?.love_letter_content;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        unlock(doc.love_letter.as_mut().ok_or(())?, config, request.id)
    })?;
    Some(proto::Sc12401 {
        result: if result.is_ok() { 0 } else { INVALID },
    })
}
