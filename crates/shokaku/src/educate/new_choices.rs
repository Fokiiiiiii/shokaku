use crate::{packet::Packet, proto};
use prost::Message;

const INVALID: u32 = 1;
const TALENT_SYSTEM: u32 = 2;
const TOPIC_SYSTEM: u32 = 3;
const CHOOSE_SYSTEM: u32 = 100;
const TALENT_COUNT: usize = 4;
const BUFF_DROP_TYPE: u32 = 4;
const TAROT_DROP_TYPE: u32 = 10_000;
const CHOICE_REFRESH_RESOURCES: &[(u32, u32)] = &[(2, 306)];
const ENTRY_REFRESH_LIMIT: u32 = 999;
const EXHAUSTED_CHOICES: [u32; 3] = [3839997, 3839998, 3839999];
const READING_TAGS: [u32; 26] = [
    15, 20, 18, 17, 16, 4, 13, 22, 19, 8, 21, 12, 3, 11, 9, 2, 6, 1, 14, 5, 10, 7, 23, 24, 25, 26,
];

struct TalentPool {
    character: u32,
    difficulty: u32,
    round: u32,
    entries: &'static [(u32, u32)],
}

include!("new_choice_data.rs");

pub struct SelectTopic;
impl Packet for SelectTopic {
    const REQUEST: u16 = 29017;
    const RESPONSE: u16 = 29018;
    type Request = proto::Cs29017;
    type Response = proto::Sc29018;
}

pub struct GetTalents;
impl Packet for GetTalents {
    const REQUEST: u16 = 29019;
    const RESPONSE: u16 = 29020;
    type Request = proto::Cs29019;
    type Response = proto::Sc29020;
}

pub struct RefreshTalent;
impl Packet for RefreshTalent {
    const REQUEST: u16 = 29021;
    const RESPONSE: u16 = 29022;
    type Request = proto::Cs29021;
    type Response = proto::Sc29022;
}

pub struct SelectTalent;
impl Packet for SelectTalent {
    const REQUEST: u16 = 29023;
    const RESPONSE: u16 = 29024;
    type Request = proto::Cs29023;
    type Response = proto::Sc29024;
}

fn empty_drops() -> proto::Tbdrops {
    proto::Tbdrops {
        base_drop: Vec::new(),
        benefit_drop: Vec::new(),
        display: proto::Tbdisplay::default(),
    }
}

fn decode_tb(
    character: &crate::educate::new_lifecycle::NewEducateCharacter,
) -> Option<proto::Tbinfo> {
    proto::Tbinfo::decode(character.tb.as_slice())
        .ok()
        .filter(|tb| tb.id != 0 && tb.round.round != 0 && tb.fsm.cache.len() == 1)
}

fn set_tb(character: &mut crate::educate::new_lifecycle::NewEducateCharacter, tb: &proto::Tbinfo) {
    character.tb = tb.encode_to_vec();
}

#[cfg(test)]
fn pick_talents(
    entries: &[(u32, u32)],
    count: usize,
    mut random_below: impl FnMut(u32) -> u32,
) -> Vec<u32> {
    let mut remaining = entries.to_vec();
    let mut selected = Vec::new();
    while selected.len() < count && !remaining.is_empty() {
        let total = remaining.iter().map(|(_, weight)| *weight).sum::<u32>();
        if total == 0 {
            break;
        }
        let roll = random_below(total);
        let mut cumulative = 0;
        let index = remaining
            .iter()
            .position(|(_, weight)| {
                cumulative += *weight;
                roll < cumulative
            })
            .unwrap_or(remaining.len() - 1);
        selected.push(remaining.remove(index).0);
    }
    selected
}

fn random_talents(entries: &[(u32, u32)], count: usize) -> Option<Vec<u32>> {
    let mut bytes = [0_u8; 4];
    let mut picks = Vec::new();
    let mut remaining = entries.to_vec();
    while picks.len() < count && !remaining.is_empty() {
        let total = remaining.iter().map(|(_, weight)| *weight).sum::<u32>();
        if total == 0 {
            break;
        }
        getrandom::fill(&mut bytes).ok()?;
        let roll = u32::from_le_bytes(bytes) % total;
        let mut cumulative = 0;
        let index = remaining
            .iter()
            .position(|(_, weight)| {
                cumulative += *weight;
                roll < cumulative
            })
            .unwrap_or(remaining.len() - 1);
        picks.push(remaining.remove(index).0);
    }
    Some(picks)
}

fn pool(character: u32, difficulty: u32, round: u32) -> Option<&'static [(u32, u32)]> {
    TALENT_POOLS
        .iter()
        .find(|pool| {
            pool.character == character && pool.difficulty == difficulty && pool.round == round
        })
        .map(|pool| pool.entries)
}

fn cache_talent(tb: &proto::Tbinfo) -> Option<&proto::Tbfsmcachetalent> {
    tb.fsm.cache.first()?.cache_talent.first()
}

pub(super) fn repair_talent_offer(tb: &mut proto::Tbinfo) -> bool {
    let Some(cache) = tb.fsm.cache[0]
        .cache_talent
        .first_mut()
        .filter(|cache| cache.finished == 0)
    else {
        return false;
    };
    let count = cache.talents.len();
    cache.talents.retain(|id| !tb.talent.talents.contains(id));
    if cache.talents.len() == count {
        return false;
    }
    let candidates: Vec<_> = pool(tb.id, tb.difficulty, tb.round.round)
        .unwrap_or(&[])
        .iter()
        .copied()
        .filter(|(id, _)| {
            !tb.talent.talents.contains(id)
                && !cache.talents.contains(id)
                && !cache.retalents.contains(id)
        })
        .collect();
    if let Some(replacements) = random_talents(&candidates, count - cache.talents.len()) {
        cache.talents.extend(replacements);
    }
    cache.finished = u32::from(cache.talents.is_empty());
    true
}

pub(crate) fn topic_node(chat_id: u32) -> Option<u32> {
    CHAT_NODES
        .iter()
        .find(|(id, _)| *id == chat_id)
        .map(|(_, node)| *node)
}

pub(crate) fn topic_ids(character: u32) -> impl Iterator<Item = u32> {
    CHAT_NODES.iter().map(|(id, _)| *id).filter(move |id| {
        if *id >= 1_000_000 {
            character == 2
        } else {
            character == 1
        }
    })
}

pub fn select_topic(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29017,
) -> Option<proto::Sc29018> {
    let Some(first_node) = topic_node(request.chat_id) else {
        return Some(proto::Sc29018 {
            result: INVALID,
            first_node: 0,
            drop: empty_drops(),
        });
    };
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        let mut tb = decode_tb(character).ok_or(())?;
        let cache = tb.fsm.cache.first_mut().ok_or(())?;
        let state = cache.cache_chat.first().ok_or(())?;
        if state.finished != 0
            || !state.chats.contains(&request.chat_id)
            || tb.fsm.current_node != 0
        {
            return Err(());
        }
        character.seen_chats.push(request.chat_id);
        tb.fsm.system_no = TOPIC_SYSTEM;
        tb.fsm.current_node = first_node;
        cache.cache_chat = vec![proto::Tbfsmcachechat {
            finished: 1,
            chats: vec![request.chat_id],
        }];
        set_tb(character, &tb);
        Ok::<_, ()>(())
    })?;
    Some(proto::Sc29018 {
        result: if result.is_ok() { 0 } else { INVALID },
        first_node: if result.is_ok() { first_node } else { 0 },
        drop: empty_drops(),
    })
}

pub fn get_talents(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29019,
) -> Option<proto::Sc29020> {
    let mut talents = Vec::new();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        let mut tb = decode_tb(character).ok_or(())?;
        repair_talent_offer(&mut tb);
        if let Some(current) = cache_talent(&tb)
            && current.finished == 0
        {
            talents = current.talents.clone();
            tb.fsm.system_no = TALENT_SYSTEM;
            set_tb(character, &tb);
            return Ok::<_, ()>(());
        }
        let entries: Vec<_> = pool(request.id, tb.difficulty, tb.round.round)
            .unwrap_or(&[])
            .iter()
            .copied()
            .filter(|(id, _)| tb.round.in_temp == 0 && !tb.talent.talents.contains(id))
            .collect();
        if entries.is_empty() {
            tb.fsm.cache[0].cache_talent = vec![proto::Tbfsmcachetalent {
                finished: 1,
                talents: Vec::new(),
                retalents: Vec::new(),
            }];
        } else {
            talents = random_talents(&entries, TALENT_COUNT).ok_or(())?;
            tb.fsm.cache[0].cache_talent = vec![proto::Tbfsmcachetalent {
                finished: 0,
                talents: talents.clone(),
                retalents: Vec::new(),
            }];
        }
        tb.fsm.system_no = TALENT_SYSTEM;
        set_tb(character, &tb);
        Ok::<_, ()>(())
    })?;
    Some(proto::Sc29020 {
        result: if result.is_ok() { 0 } else { INVALID },
        talents: if result.is_ok() { talents } else { Vec::new() },
    })
}

pub fn refresh_talent(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29021,
) -> Option<proto::Sc29022> {
    let mut replacement = 0;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        let mut tb = decode_tb(character).ok_or(())?;
        if tb.fsm.system_no != TALENT_SYSTEM {
            return Err(());
        }
        let entries = pool(request.id, tb.difficulty, tb.round.round).ok_or(())?;
        let cache = tb.fsm.cache[0].cache_talent.first_mut().ok_or(())?;
        if cache.finished != 0 || !cache.talents.contains(&request.talent) {
            return Err(());
        }
        let mut excluded = cache.talents.clone();
        excluded.extend_from_slice(&cache.retalents);
        excluded.extend_from_slice(&tb.talent.talents);
        let candidates: Vec<_> = entries
            .iter()
            .copied()
            .filter(|(id, _)| !excluded.contains(id))
            .collect();
        let reroll = random_talents(&candidates, 1).ok_or(())?;
        replacement = *reroll.first().ok_or(())?;
        let index = cache
            .talents
            .iter()
            .position(|id| *id == request.talent)
            .ok_or(())?;
        cache.talents[index] = replacement;
        cache.retalents.push(replacement);
        set_tb(character, &tb);
        Ok::<_, ()>(())
    })?;
    Some(proto::Sc29022 {
        result: if result.is_ok() { 0 } else { INVALID },
        talent: if result.is_ok() { replacement } else { 0 },
    })
}

pub fn select_talent(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29023,
) -> Option<proto::Sc29024> {
    let mut drop = empty_drops();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        let mut tb = decode_tb(character).ok_or(())?;
        if tb.fsm.system_no != TALENT_SYSTEM {
            return Err(());
        }
        let state = tb.fsm.cache[0].cache_talent.first_mut().ok_or(())?;
        if state.finished != 0 || !state.talents.contains(&request.talent) {
            return Err(());
        }
        if tb.talent.talents.contains(&request.talent) {
            return Err(());
        }
        state.finished = 1;
        tb.talent.talents.push(request.talent);
        grant_choice(&mut tb, character, ctx.gamedata, request.talent, &mut drop)?;
        set_tb(character, &tb);
        Ok::<_, ()>(())
    })?;
    Some(proto::Sc29024 {
        result: if result.is_ok() { 0 } else { INVALID },
        drop: if result.is_ok() { drop } else { empty_drops() },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weighted_talent_draw_is_without_replacement_and_injectable() {
        let entries = [(10, 4), (20, 2), (30, 1)];
        let mut rolls = [0, 0, 0].into_iter();
        let selected = pick_talents(&entries, 3, |_| rolls.next().unwrap());
        assert_eq!(selected, [10, 20, 30]);
    }

    #[test]
    fn saved_talent_offer_replaces_only_an_already_owned_candidate() {
        let character = super::super::new_lifecycle::initial_character(1, 0, 0);
        let mut tb = decode_tb(&character).unwrap();
        let entries = pool(1, 0, 1).unwrap();
        tb.talent.talents.push(entries[0].0);
        tb.fsm.cache[0].cache_talent.push(proto::Tbfsmcachetalent {
            finished: 0,
            talents: vec![entries[0].0, entries[1].0, entries[2].0],
            retalents: vec![entries[3].0],
        });
        assert!(repair_talent_offer(&mut tb));
        let fixed = cache_talent(&tb).unwrap();
        assert_eq!(fixed.talents.len(), 3);
        assert_eq!(fixed.talents[..2], [entries[1].0, entries[2].0]);
        assert!(![entries[0].0, entries[3].0].contains(&fixed.talents[2]));
        assert!(!repair_talent_offer(&mut tb));
    }
}

pub struct RequestChoices;
impl Packet for RequestChoices {
    const REQUEST: u16 = 29107;
    const RESPONSE: u16 = 29108;
    type Request = proto::Cs29107;
    type Response = proto::Sc29108;
}

pub struct MakeChoice;
impl Packet for MakeChoice {
    const REQUEST: u16 = 29103;
    const RESPONSE: u16 = 29104;
    type Request = proto::Cs29103;
    type Response = proto::Sc29104;
}

pub struct RefreshChoice;
impl Packet for RefreshChoice {
    const REQUEST: u16 = 29105;
    const RESPONSE: u16 = 29106;
    type Request = proto::Cs29105;
    type Response = proto::Sc29106;
}

pub struct ReplaceTarot;
impl Packet for ReplaceTarot {
    const REQUEST: u16 = 29120;
    const RESPONSE: u16 = 29121;
    type Request = proto::Cs29120;
    type Response = proto::Sc29121;
}

fn entry_pool(character: u32) -> Option<&'static [u32]> {
    match character {
        1 => Some(VISIBLE_ENTRIES_1),
        2 => Some(VISIBLE_ENTRIES_2),
        _ => None,
    }
}

fn tarot_ids(character: u32) -> &'static [u32] {
    match character {
        2 => VISIBLE_TAROTS_2,
        _ => &[],
    }
}

pub(super) fn initial_tarot_choice(tb: &mut proto::Tbinfo) -> Option<()> {
    let held: Vec<_> = tb.benefit.actives.iter().map(|active| active.id).collect();
    let selects = draw_choices(tarot_ids(tb.id), &held, TAROT_DROP_TYPE)?;
    let mut cache = proto::Tbfsmcache::default();
    cache.cache_nin1.push(proto::Tbfsmcachenin1 {
        selects,
        reroll_count: vec![0; 3],
        is_from_shop: 0,
    });
    tb.fsm.priority_fsm.insert(
        0,
        proto::Tbfsm {
            system_no: CHOOSE_SYSTEM,
            cache: vec![cache],
            ..proto::Tbfsm::default()
        },
    );
    Some(())
}

fn pool_for_choice(character: u32, drop_type: u32) -> Option<&'static [u32]> {
    match drop_type {
        BUFF_DROP_TYPE => entry_pool(character),
        TAROT_DROP_TYPE if !tarot_ids(character).is_empty() => Some(tarot_ids(character)),
        _ => None,
    }
}

fn choose_entries(
    entries: &[u32],
    excluded: &[u32],
    count: usize,
    mut random_below: impl FnMut(u32) -> Option<u32>,
) -> Option<Vec<u32>> {
    let mut remaining: Vec<_> = entries
        .iter()
        .copied()
        .filter(|id| !excluded.contains(id))
        .collect();
    let mut selected = Vec::new();
    while selected.len() < count && !remaining.is_empty() {
        let index = random_below(remaining.len() as u32)? as usize;
        selected.push(remaining.remove(index.min(remaining.len() - 1)));
    }
    Some(selected)
}

fn random_entries(entries: &[u32], excluded: &[u32], count: usize) -> Option<Vec<u32>> {
    choose_entries(entries, excluded, count, |limit| {
        let mut bytes = [0_u8; 4];
        getrandom::fill(&mut bytes).ok()?;
        Some(u32::from_le_bytes(bytes) % limit)
    })
}

fn reading_pool(data: &crate::player::gamedata::GameData, id: u32) -> Option<Vec<u32>> {
    let offset = id.checked_sub(3830008)? as usize % READING_TAGS.len();
    if id > 3830059 {
        return None;
    }
    let tag = READING_TAGS[offset];
    Some(
        data.child2_benefit_list
            .iter()
            .filter_map(|(&id, row)| {
                let field = |key| super::new_rules::field(row, key);
                (field("character") == Some(2)
                    && field("type") == Some(4)
                    && field("tarot_tag") == Some(tag)
                    && field("benefit_level") == Some(1)
                    && field("is_show") == Some(1))
                .then_some(id)
            })
            .collect(),
    )
}

fn choice_pool(
    data: Option<&crate::player::gamedata::GameData>,
    character: u32,
    shop_pool: Option<u32>,
    kind: u32,
) -> Option<Vec<u32>> {
    match shop_pool {
        Some(1000 | 3200103) => Some(tarot_ids(character).to_vec()),
        Some(id) => reading_pool(data?, id),
        None => pool_for_choice(character, kind).map(<[u32]>::to_vec),
    }
}

fn exclusions(data: Option<&crate::player::gamedata::GameData>, tb: &proto::Tbinfo) -> Vec<u32> {
    let mut held: Vec<_> = tb.benefit.actives.iter().map(|active| active.id).collect();
    if let Some(data) = data {
        held.extend(data.child2_benefit_list.iter().filter_map(|(&id, row)| {
            let next = super::new_rules::field(row, "next_level")?;
            (next != 0 && tb.benefit.actives.iter().any(|active| active.id == next)).then_some(id)
        }));
    }
    held
}

fn draw_choices(pool: &[u32], held: &[u32], kind: u32) -> Option<Vec<proto::Tbdrop>> {
    let mut ids = random_entries(pool, held, 3)?;
    ids.extend(EXHAUSTED_CHOICES.into_iter().take(3 - ids.len()));
    Some(
        ids.into_iter()
            .map(|id| proto::Tbdrop {
                r#type: if EXHAUSTED_CHOICES.contains(&id) {
                    BUFF_DROP_TYPE
                } else {
                    kind
                },
                id,
                number: 1,
            })
            .collect(),
    )
}

pub(super) fn record_benefit(
    character: &mut super::new_lifecycle::NewEducateCharacter,
    id: u32,
) -> Result<(), ()> {
    let mut permanent = decode_permanent(character).ok_or(())?;
    if !permanent.tarot_archive.contains(&id) {
        permanent.tarot_archive.push(id);
        character.permanent = permanent.encode_to_vec();
    }
    Ok(())
}

fn grant_choice(
    tb: &mut proto::Tbinfo,
    character: &mut super::new_lifecycle::NewEducateCharacter,
    data: Option<&crate::player::gamedata::GameData>,
    id: u32,
    drop: &mut proto::Tbdrops,
) -> Result<(), ()> {
    if EXHAUSTED_CHOICES.contains(&id) {
        let reward = super::new_map_and_interactions::give_rewards(
            tb,
            data,
            Vec::new(),
            vec![(2, 301, 200)],
        );
        drop.benefit_drop.extend(reward.benefit_drop);
        return Ok(());
    }
    add_active_benefit(tb, id);
    record_benefit(character, id)?;
    drop.benefit_drop.push(proto::Tbdrop {
        r#type: BUFF_DROP_TYPE,
        id,
        number: 1,
    });
    if let Some(pool) = data.and_then(|data| {
        super::new_map_and_interactions::buff_effects(data, id)
            .filter(|row| super::new_rules::field(row, "trigger") == Some(13))
            .filter(|row| super::new_rules::matches(data, tb, &row["condition"]))
            .flat_map(|row| row["effect"].as_array().into_iter().flatten())
            .find_map(|effect| {
                (effect[0].as_u64() == Some(14) && effect[1].as_u64() == Some(u64::from(id)))
                    .then(|| reading_pool(data, id))
                    .flatten()
            })
    }) {
        let held = exclusions(data, tb);
        if let Some(reward) = random_entries(&pool, &held, 1).ok_or(())?.first() {
            add_active_benefit(tb, *reward);
            record_benefit(character, *reward)?;
            drop.benefit_drop.push(proto::Tbdrop {
                r#type: BUFF_DROP_TYPE,
                id: *reward,
                number: 1,
            });
        }
    }
    Ok(())
}

fn decode_permanent(
    character: &crate::educate::new_lifecycle::NewEducateCharacter,
) -> Option<proto::Tbpermanent> {
    proto::Tbpermanent::decode(character.permanent.as_slice()).ok()
}

fn add_active_benefit(tb: &mut proto::Tbinfo, id: u32) {
    if let Some(active) = tb.benefit.actives.iter_mut().find(|active| active.id == id) {
        active.round = tb.round.round;
    } else {
        tb.benefit.actives.push(proto::Tbbf {
            id,
            round: tb.round.round,
            is_pending: 0,
        });
    }
}

pub fn request_choices(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29107,
) -> Option<proto::Sc29108> {
    let mut cache = None;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        let mut tb = decode_tb(character).ok_or(())?;
        let held = exclusions(ctx.gamedata, &tb);
        let priority = if tb
            .fsm
            .priority_fsm
            .first()
            .is_some_and(|state| state.system_no == CHOOSE_SYSTEM)
        {
            &mut tb.fsm.priority_fsm[0]
        } else {
            tb.fsm.priority_fsm.insert(
                0,
                proto::Tbfsm {
                    system_no: CHOOSE_SYSTEM,
                    current_node: 0,
                    ..proto::Tbfsm::default()
                },
            );
            &mut tb.fsm.priority_fsm[0]
        };
        if priority.cache.is_empty() {
            priority.cache.push(proto::Tbfsmcache::default());
        }
        let cache_slot = &mut priority.cache[0];
        if cache_slot.cache_nin1.is_empty() {
            cache_slot.cache_nin1.push(proto::Tbfsmcachenin1::default());
        }
        let choice = &mut cache_slot.cache_nin1[0];
        if choice.selects.is_empty() {
            let shop_pool = (choice.is_from_shop != 0).then_some(priority.current_node);
            let kind = if matches!(shop_pool, Some(1000 | 3200103)) {
                TAROT_DROP_TYPE
            } else {
                BUFF_DROP_TYPE
            };
            let pool = choice_pool(ctx.gamedata, request.id, shop_pool, kind).ok_or(())?;
            choice.selects = draw_choices(&pool, &held, kind).ok_or(())?;
            choice.reroll_count = vec![0; choice.selects.len()];
        }
        cache = Some(choice.clone());
        character.tb = tb.encode_to_vec();
        Ok::<_, ()>(())
    })?;
    Some(proto::Sc29108 {
        result: if result.is_ok() { 0 } else { INVALID },
        cache: if result.is_ok() { cache } else { None },
    })
}

pub fn make_choice(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29103,
) -> Option<proto::Sc29104> {
    let mut drop = empty_drops();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        let mut tb = decode_tb(character).ok_or(())?;
        let state = tb.fsm.priority_fsm.first_mut().ok_or(())?;
        if state.system_no != CHOOSE_SYSTEM {
            return Err(());
        }
        let choice = state
            .cache
            .first_mut()
            .and_then(|cache| cache.cache_nin1.first_mut())
            .ok_or(())?;
        let index = request.index.checked_sub(1).ok_or(())? as usize;
        let selected = choice.selects.get(index).ok_or(())?;
        let selected_id = selected.id;
        let selected_drop_type = selected.r#type;
        if selected.number <= 0
            || (!EXHAUSTED_CHOICES.contains(&selected_id)
                && !choice_pool(
                    ctx.gamedata,
                    request.id,
                    (choice.is_from_shop != 0).then_some(state.current_node),
                    selected_drop_type,
                )
                .is_some_and(|pool| pool.contains(&selected_id)))
        {
            return Err(());
        }
        if selected_drop_type == TAROT_DROP_TYPE {
            let current_tarot = tb
                .benefit
                .actives
                .iter()
                .find(|active| tarot_ids(request.id).contains(&active.id))
                .map(|active| active.id);
            if current_tarot.is_some() {
                tb.fsm.tarot_selects.push(selected_id);
                drop.benefit_drop.push(proto::Tbdrop {
                    r#type: BUFF_DROP_TYPE,
                    id: selected_id,
                    number: 1,
                });
            } else {
                add_active_benefit(&mut tb, selected_id);
                drop.benefit_drop.push(proto::Tbdrop {
                    r#type: TAROT_DROP_TYPE,
                    id: selected_id,
                    number: 1,
                });
                record_benefit(character, selected_id)?;
            }
        } else {
            grant_choice(&mut tb, character, ctx.gamedata, selected_id, &mut drop)?;
        }
        tb.fsm.priority_fsm.remove(0);
        character.tb = tb.encode_to_vec();
        Ok::<_, ()>(())
    })?;
    Some(proto::Sc29104 {
        result: if result.is_ok() { 0 } else { INVALID },
        drop: if result.is_ok() { drop } else { empty_drops() },
    })
}

pub fn refresh_choice(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29105,
) -> Option<proto::Sc29106> {
    let mut cache = None;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        let mut tb = decode_tb(character).ok_or(())?;
        let mut excluded = exclusions(ctx.gamedata, &tb);
        let state = tb.fsm.priority_fsm.first_mut().ok_or(())?;
        if state.system_no != CHOOSE_SYSTEM {
            return Err(());
        }
        let choice = state
            .cache
            .first_mut()
            .and_then(|cache| cache.cache_nin1.first_mut())
            .ok_or(())?;
        let index = request.index.checked_sub(1).ok_or(())? as usize;
        if index >= choice.selects.len() {
            return Err(());
        }
        let selected = choice.selects[index].clone();
        if choice
            .selects
            .iter()
            .any(|entry| EXHAUSTED_CHOICES.contains(&entry.id))
        {
            return Err(());
        }
        let entries = choice_pool(
            ctx.gamedata,
            request.id,
            (choice.is_from_shop != 0).then_some(state.current_node),
            selected.r#type,
        )
        .ok_or(())?;
        let limit = if selected.r#type == TAROT_DROP_TYPE {
            1
        } else {
            ENTRY_REFRESH_LIMIT
        };
        if choice.reroll_count.get(index).copied().unwrap_or(0) >= limit {
            return Err(());
        }
        excluded.extend(choice.selects.iter().map(|entry| entry.id));
        let replacement = random_entries(&entries, &excluded, 1)
            .ok_or(())?
            .first()
            .copied()
            .unwrap_or(EXHAUSTED_CHOICES[0]);
        let refresh_resource = CHOICE_REFRESH_RESOURCES
            .iter()
            .find(|(character_id, _)| *character_id == request.id)
            .map(|(_, resource_id)| *resource_id)
            .ok_or(())?;
        let resource = tb
            .res
            .resource
            .iter_mut()
            .find(|resource| resource.key == refresh_resource)
            .ok_or(())?;
        if resource.value == 0 {
            return Err(());
        }
        resource.value -= 1;
        choice.selects[index].id = replacement;
        if EXHAUSTED_CHOICES.contains(&replacement) {
            choice.selects[index].r#type = BUFF_DROP_TYPE;
        }
        if choice.reroll_count.len() <= index {
            choice.reroll_count.resize(index + 1, 0);
        }
        choice.reroll_count[index] = choice.reroll_count[index].saturating_add(1);
        cache = Some(choice.clone());
        character.tb = tb.encode_to_vec();
        Ok::<_, ()>(())
    })?;
    Some(proto::Sc29106 {
        result: if result.is_ok() { 0 } else { INVALID },
        cache: if result.is_ok() { cache } else { None },
    })
}

pub fn replace_tarot(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29120,
) -> Option<proto::Sc29121> {
    let mut drop = empty_drops();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        let mut tb = decode_tb(character).ok_or(())?;
        let incoming = if let Some(incoming) = tb.fsm.tarot_selects.first() {
            *incoming
        } else {
            tarot_ids(request.id)
                .iter()
                .copied()
                .find(|id| !tb.benefit.actives.iter().any(|active| active.id == *id))
                .ok_or(())?
        };
        if !tarot_ids(request.id).contains(&incoming) {
            return Err(());
        }
        let current_tarots: Vec<_> = tb
            .benefit
            .actives
            .iter()
            .filter(|active| tarot_ids(request.id).contains(&active.id))
            .map(|active| active.id)
            .collect();
        let current = *current_tarots.first().ok_or(())?;
        if request.tarot_id != 0 && request.tarot_id != incoming {
            return Err(());
        }
        if request.tarot_id == incoming {
            let old_index = tb
                .benefit
                .actives
                .iter()
                .position(|active| active.id == current)
                .ok_or(())?;
            tb.benefit.actives.remove(old_index);
            add_active_benefit(&mut tb, incoming);
            drop.benefit_drop.push(proto::Tbdrop {
                r#type: BUFF_DROP_TYPE,
                id: current,
                number: -1,
            });
            drop.benefit_drop.push(proto::Tbdrop {
                r#type: TAROT_DROP_TYPE,
                id: incoming,
                number: 1,
            });
        }
        if !tb.fsm.tarot_selects.is_empty() {
            tb.fsm.tarot_selects.remove(0);
        }
        character.tb = tb.encode_to_vec();
        if request.tarot_id == incoming {
            let mut permanent = decode_permanent(character).ok_or(())?;
            if !permanent.tarot_archive.contains(&incoming) {
                permanent.tarot_archive.push(incoming);
            }
            character.permanent = permanent.encode_to_vec();
        }
        Ok::<_, ()>(())
    })?;
    Some(proto::Sc29121 {
        result: if result.is_ok() { 0 } else { INVALID },
        drop: if result.is_ok() { drop } else { empty_drops() },
    })
}

#[cfg(test)]
mod choice_packet_tests {
    use super::*;
    use crate::{
        login::Region,
        network::router::{Commander, Ctx, FixedClock},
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
                "new-educate-choice-packets-{}-{}",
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
    fn entry_choice_draw_is_without_replacement_and_injectable() {
        let mut rolls = [0, 0, 0].into_iter();
        assert_eq!(
            choose_entries(&[10, 20, 30], &[], 3, |_| Some(rolls.next().unwrap())).unwrap(),
            [10, 20, 30]
        );
    }

    #[test]
    fn choice_refresh_selection_and_tarot_replacement_follow_client_flow() {
        let temp = TempDir::new();
        let path = temp.0.join("state.json");
        fs::write(&path, r#"{"region":"JP","account_id":77,"commander_id":77,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined"}"#).unwrap();
        let player = PlayerState::load(
            &path,
            Region::Jp,
            AuthenticatedProfile {
                account_id: 77,
                commander_id: 77,
                level: 1,
            },
            &Default::default(),
        )
        .unwrap();
        let clock = FixedClock(100);
        let ctx = Ctx {
            player_state: Some(&player),
            grant: None,
            snapshot: None,
            gamedata: None,
            clock: &clock,
        };
        let commander = Commander(77);
        assert_eq!(
            crate::educate::new_lifecycle::request(&ctx, commander, proto::Cs29001 { id: 1 })
                .unwrap()
                .result,
            0
        );
        let talents = get_talents(&ctx, commander, proto::Cs29019 { id: 1 }).unwrap();
        let talent = talents.talents[0];
        let selected = select_talent(&ctx, commander, proto::Cs29023 { id: 1, talent }).unwrap();
        assert_eq!(selected.result, 0);
        assert!(selected.drop.base_drop.is_empty());
        assert_eq!(
            selected.drop.benefit_drop,
            [proto::Tbdrop {
                r#type: 4,
                id: talent,
                number: 1
            }]
        );
        assert_eq!(
            crate::educate::new_lifecycle::request(&ctx, commander, proto::Cs29001 { id: 2 })
                .unwrap()
                .result,
            0
        );
        let choices = request_choices(&ctx, commander, proto::Cs29107 { id: 2 }).unwrap();
        assert_eq!(choices.result, 0);
        assert_eq!(choices.cache.as_ref().unwrap().selects.len(), 3);
        assert_eq!(
            refresh_choice(&ctx, commander, proto::Cs29105 { id: 2, index: 1 })
                .unwrap()
                .result,
            0
        );
        assert_eq!(
            make_choice(&ctx, commander, proto::Cs29103 { id: 2, index: 1 })
                .unwrap()
                .result,
            0
        );
        assert!(matches!(
            player.write(Some(77), |doc| {
                let character = doc
                    .new_educate
                    .as_mut()
                    .unwrap()
                    .characters
                    .get_mut(&2)
                    .unwrap();
                let mut tb = proto::Tbinfo::decode(character.tb.as_slice()).unwrap();
                tb.benefit.actives.push(proto::Tbbf {
                    id: 3810701,
                    round: 1,
                    is_pending: 0,
                });
                tb.fsm.tarot_selects.push(3810621);
                character.tb = tb.encode_to_vec();
                Ok::<_, ()>(())
            }),
            Some(Ok(()))
        ));
        let replace = replace_tarot(
            &ctx,
            commander,
            proto::Cs29120 {
                id: 2,
                tarot_id: 3810621,
            },
        )
        .unwrap();
        assert_eq!(replace.result, 0);
        assert_eq!(replace.drop.benefit_drop[1].id, 3810621);
    }
}
