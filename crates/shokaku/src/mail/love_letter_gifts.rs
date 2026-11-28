use crate::{inventory::ledger::Inventory, packet::Packet, proto};
use std::collections::BTreeMap;

pub struct RealizeGifts;
impl Packet for RealizeGifts {
    const REQUEST: u16 = 12_404;
    const RESPONSE: u16 = 12_405;
    type Request = proto::Cs12404;
    type Response = proto::Sc12405;
}

pub struct LetterContent;
impl Packet for LetterContent {
    const REQUEST: u16 = 12_410;
    const RESPONSE: u16 = 12_411;
    type Request = proto::Cs12410;
    type Response = proto::Sc12411;
}

fn realized_group(
    gift: &proto::PtOldLoverItem,
    letters: &BTreeMap<u32, crate::mail::love_letter_unlock::Letter>,
    characters: &BTreeMap<u32, crate::mail::love_letter_data::Character>,
) -> Option<(u32, u32)> {
    letters.iter().find_map(|(&letter_id, letter)| {
        if letter.year != gift.year || !letter.love_item.contains(&gift.item_id) {
            return None;
        }
        let character = characters.get(&letter.ship_group)?;
        let valid_group = gift.group_id == 0
            || gift.group_id == letter.ship_group
            || character.relate_group_id.contains(&gift.group_id);
        valid_group.then_some((letter.ship_group, letter_id))
    })
}

pub fn realize(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs12404,
) -> Option<proto::Sc12405> {
    let snapshot = ctx.snapshot?;
    let inventory = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    let ledger = ctx.player_state?.read(Some(commander.0), |doc| {
        doc.inventory.clone().unwrap_or_default()
    })?;
    let owned = inventory.effective(&ledger);
    let config = ctx.gamedata?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        if request.item_list.len() > 100_000 {
            return Err(());
        }
        let mut counts = BTreeMap::<u32, u32>::new();
        let mut years = std::collections::BTreeSet::new();
        let mut replacements = Vec::with_capacity(request.item_list.len());
        let mut new_records = Vec::with_capacity(request.item_list.len());
        let mut deltas = BTreeMap::<u32, i64>::new();
        for item in &request.item_list {
            if !years.insert(item.year) {
                return Err(());
            }
            let Some((group, letter_id)) = realized_group(
                item,
                &config.love_letter_content,
                &config.love_letter_characters,
            ) else {
                return Err(());
            };
            let count = counts.entry(item.item_id).or_default();
            *count = count.checked_add(1).ok_or(())?;
            if u64::from(*count)
                > owned.balance(crate::inventory::ledger::DropKind::Item, item.item_id)
            {
                return Err(());
            }
            replacements.push(crate::mail::love_letter_data::ConvertedItem {
                item_id: item.item_id,
                group_id: item.group_id,
                year: item.year,
            });
            new_records.push((group, letter_id));
            *deltas.entry(group).or_default() += 1;
        }
        let state = doc.love_letter.get_or_insert_with(Default::default);
        for old in &state.converted {
            let old_item = proto::PtOldLoverItem {
                item_id: old.item_id,
                group_id: old.group_id,
                year: old.year,
            };
            if let Some((group, _)) = realized_group(
                &old_item,
                &config.love_letter_content,
                &config.love_letter_characters,
            ) {
                *deltas.entry(group).or_default() -= 1;
            }
        }
        for (group, delta) in deltas {
            if delta == 0 {
                continue;
            }
            let character = config.love_letter_characters.get(&group).ok_or(())?;
            let medal = state
                .medals
                .entry(group)
                .or_insert(crate::mail::love_letter_data::Medal { exp: 0, level: 0 });
            medal.exp = (i64::from(medal.exp) + i64::from(character.exp_up) * delta)
                .max(0)
                .min(i64::from(u32::MAX)) as u32;
            medal.level = (i64::from(medal.level) + delta)
                .max(0)
                .min(i64::from(u32::MAX)) as u32;
        }
        state.converted = replacements;
        state.converted_letters.clear();
        for (group, letter_id) in new_records {
            state
                .converted_letters
                .entry(group)
                .or_default()
                .push(letter_id);
        }
        Ok::<_, ()>(())
    })?;
    Some(proto::Sc12405 {
        result: u32::from(result.is_err()),
    })
}

pub fn content(
    ctx: &crate::network::router::Ctx<'_>,
    _commander: crate::network::router::Commander,
    request: proto::Cs12410,
) -> Option<proto::Sc12411> {
    let data = ctx.gamedata?;
    Some(proto::Sc12411 {
        content: letter_text(
            request.letter_id,
            &data.love_letter_texts,
            &data.love_letter_content,
        )
        .unwrap_or_default()
        .to_owned(),
    })
}

pub(super) fn letter_text<'a>(
    id: u32,
    texts: &'a BTreeMap<u32, String>,
    letters: &'a BTreeMap<u32, crate::mail::love_letter_unlock::Letter>,
) -> Option<&'a str> {
    texts
        .get(&id)
        .map(String::as_str)
        .filter(|text| !text.is_empty())
        .or_else(|| letters.get(&id)?.content.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{mail::love_letter_data::Character, mail::love_letter_unlock::Letter};

    #[test]
    fn letter_body_is_resolved_by_id_from_server_texts() {
        let texts = BTreeMap::from([(101, "First letter".into()), (102, "Second letter".into())]);
        assert_eq!(
            letter_text(102, &texts, &BTreeMap::new()),
            Some("Second letter")
        );
        assert_eq!(letter_text(103, &texts, &BTreeMap::new()), None);
    }

    #[test]
    fn gift_matching_uses_item_year_and_related_group() {
        let letters = BTreeMap::from([(
            2025001,
            Letter {
                ship_group: 42,
                year: 2025,
                love_item: vec![77],
                content: None,
            },
        )]);
        let characters = BTreeMap::from([(
            42,
            Character {
                exp_up: 100,
                exp_upper_limit: 1000,
                relate_group_id: vec![43],
            },
        )]);
        let gift = proto::PtOldLoverItem {
            item_id: 77,
            group_id: 43,
            year: 2025,
        };
        assert_eq!(
            realized_group(&gift, &letters, &characters),
            Some((42, 2025001))
        );
        assert!(
            realized_group(
                &proto::PtOldLoverItem { year: 2024, ..gift },
                &letters,
                &characters
            )
            .is_none()
        );
    }
}
