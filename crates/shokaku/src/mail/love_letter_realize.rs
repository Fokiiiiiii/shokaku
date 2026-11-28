use crate::{
    inventory::ledger::{DropKind, Inventory},
    network::router::{Commander, Ctx},
    packet::Packet,
    proto,
};
use std::collections::{BTreeMap, BTreeSet};

pub struct Realize;
impl Packet for Realize {
    const REQUEST: u16 = 12_404;
    const RESPONSE: u16 = 12_405;
    type Request = proto::Cs12404;
    type Response = proto::Sc12405;
}

pub struct Content;
impl Packet for Content {
    const REQUEST: u16 = 12_410;
    const RESPONSE: u16 = 12_411;
    type Request = proto::Cs12410;
    type Response = proto::Sc12411;
}

fn gift_group(
    gift: &proto::PtOldLoverItem,
    letters: &BTreeMap<u32, crate::mail::love_letter_unlock::Letter>,
    characters: &BTreeMap<u32, crate::mail::love_letter_data::Character>,
) -> Option<u32> {
    letters.values().find_map(|letter| {
        if letter.year != gift.year || !letter.love_item.contains(&gift.item_id) {
            return None;
        }
        let character = characters.get(&letter.ship_group)?;
        let allowed = gift.group_id == 0
            || gift.group_id == letter.ship_group
            || character.relate_group_id.contains(&gift.group_id);
        allowed.then_some(letter.ship_group)
    })
}

fn realize(
    state: &mut crate::mail::love_letter_data::LoveLetterState,
    request: &proto::Cs12404,
    letters: &BTreeMap<u32, crate::mail::love_letter_unlock::Letter>,
    characters: &BTreeMap<u32, crate::mail::love_letter_data::Character>,
    inventory: &Inventory,
) -> Result<(), ()> {
    let mut years = BTreeSet::new();
    let mut item_counts = BTreeMap::<u32, u64>::new();
    let mut new_by_group = BTreeMap::<u32, Vec<u32>>::new();
    let mut new_counts = BTreeMap::<u32, i64>::new();
    for gift in &request.item_list {
        let group = gift_group(gift, letters, characters).ok_or(())?;
        if gift.item_id == 0 || gift.year == 0 || !years.insert(gift.year) {
            return Err(());
        }
        let count = item_counts.entry(gift.item_id).or_default();
        *count += 1;
        if *count > inventory.balance(DropKind::Item, gift.item_id) {
            return Err(());
        }
        let letter_id = letters
            .iter()
            .find_map(|(&id, letter)| {
                (letter.ship_group == group
                    && letter.year == gift.year
                    && letter.love_item.contains(&gift.item_id))
                .then_some(id)
            })
            .ok_or(())?;
        new_by_group.entry(group).or_default().push(letter_id);
        *new_counts.entry(group).or_default() += 1;
    }
    for gift in &state.converted {
        let proto_gift = proto::PtOldLoverItem {
            item_id: gift.item_id,
            group_id: gift.group_id,
            year: gift.year,
        };
        if let Some(group) = gift_group(&proto_gift, letters, characters) {
            *new_counts.entry(group).or_default() -= 1;
        }
    }
    for (&group, &delta) in &new_counts {
        let character = characters.get(&group).ok_or(())?;
        let medal = state
            .medals
            .entry(group)
            .or_insert(crate::mail::love_letter_data::Medal { exp: 0, level: 0 });
        let exp_delta = i64::from(character.exp_up) * delta;
        medal.exp = (i64::from(medal.exp) + exp_delta)
            .clamp(0, i64::from(character.exp_upper_limit)) as u32;
        medal.level = (i64::from(medal.level) + delta).max(0) as u32;
    }
    state.converted = request
        .item_list
        .iter()
        .map(|gift| crate::mail::love_letter_data::ConvertedItem {
            item_id: gift.item_id,
            group_id: gift.group_id,
            year: gift.year,
        })
        .collect();
    state.converted_letters = new_by_group;
    Ok(())
}

pub fn realize_route(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs12404,
) -> Option<proto::Sc12405> {
    let config = ctx.gamedata?;
    let snapshot = ctx.snapshot?;
    let inventory = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc.love_letter.clone().unwrap_or_default();
        realize(
            &mut state,
            &request,
            &config.love_letter_content,
            &config.love_letter_characters,
            &inventory.effective(&doc.inventory.clone().unwrap_or_default()),
        )?;
        doc.love_letter = Some(state);
        Ok::<_, ()>(())
    })?;
    Some(proto::Sc12405 {
        result: u32::from(result.is_err()),
    })
}

pub fn content_route(
    _ctx: &Ctx<'_>,
    _commander: Commander,
    _request: proto::Cs12410,
) -> Option<proto::Sc12411> {
    Some(proto::Sc12411 {
        content: String::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mail::love_letter_data;
    use prost::Message;

    #[test]
    fn realizes_valid_gifts_and_replaces_previous_gift_set_without_consuming_items() {
        let letters = BTreeMap::from([(
            9001,
            crate::mail::love_letter_unlock::Letter {
                ship_group: 42,
                year: 2025,
                love_item: vec![501],
                content: None,
            },
        )]);
        let characters = BTreeMap::from([(
            42,
            love_letter_data::Character {
                exp_up: 200,
                exp_upper_limit: 12000,
                relate_group_id: vec![43],
            },
        )]);
        let inventory = Inventory::from_login(
            &proto::Sc11003::default().encode_to_vec(),
            &proto::Sc15001 {
                item_list: vec![proto::Iteminfo { id: 501, count: 1 }],
                limit_list: Vec::new(),
                item_misc_list: Vec::new(),
            }
            .encode_to_vec(),
        )
        .unwrap();
        let mut state = love_letter_data::LoveLetterState::default();
        realize(
            &mut state,
            &proto::Cs12404 {
                item_list: vec![proto::PtOldLoverItem {
                    item_id: 501,
                    group_id: 43,
                    year: 2025,
                }],
            },
            &letters,
            &characters,
            &inventory,
        )
        .unwrap();
        assert_eq!(state.medals.get(&42).unwrap().exp, 200);
        assert_eq!(state.converted_letters[&42], vec![9001]);
        assert_eq!(inventory.balance(DropKind::Item, 501), 1);
    }

    #[test]
    fn invalid_or_unowned_gift_is_rejected() {
        let mut letters = BTreeMap::new();
        letters.insert(
            1,
            crate::mail::love_letter_unlock::Letter {
                ship_group: 2,
                year: 2025,
                love_item: vec![3],
                content: None,
            },
        );
        let characters = BTreeMap::from([(
            2,
            love_letter_data::Character {
                exp_up: 10,
                exp_upper_limit: 100,
                relate_group_id: Vec::new(),
            },
        )]);
        let inventory = Inventory::default();
        let mut state = love_letter_data::LoveLetterState::default();
        assert!(
            realize(
                &mut state,
                &proto::Cs12404 {
                    item_list: vec![proto::PtOldLoverItem {
                        item_id: 3,
                        group_id: 2,
                        year: 2025,
                    }],
                },
                &letters,
                &characters,
                &inventory,
            )
            .is_err()
        );
    }
}
