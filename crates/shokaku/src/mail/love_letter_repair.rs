use crate::{
    inventory::ledger::{Cost, DropKind, Inventory, Ledger},
    mail::{lists::Mailbox, love_letter_gifts::letter_text},
    network::router::{Commander, Ctx},
    packet::Packet,
    player::{
        document::PlayerDocument,
        gamedata::{GameData, list_entries, list_entry},
    },
    proto::*,
    wire::{WireMessage, WireValue},
};
use prost::Message;
use serde::Deserialize;
use serde_json::Value;

pub struct Check;
impl Packet for Check {
    const REQUEST: u16 = 30016;
    const RESPONSE: u16 = 30017;
    type Request = Cs30016;
    type Response = Sc30017;
}

pub struct Repair;
impl Packet for Repair {
    const REQUEST: u16 = 30018;
    const RESPONSE: u16 = 30019;
    type Request = Cs30018;
    type Response = Sc30019;
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct LegacyLetter {
    ship_group_id: u32,
    year: u32,
}

fn entry(row: &Value, index: usize) -> Option<u32> {
    u32::try_from(list_entry(row, index)?.as_u64()?).ok()
}

fn allowed_years(rows: &Value, item: u32) -> Option<Vec<u32>> {
    let row = list_entries(rows)
        .ok()?
        .into_iter()
        .find(|row| entry(row, 0) == Some(item))?;
    let years = list_entry(row, 1)?;
    if let Some(year) = years.as_u64() {
        return Some(vec![u32::try_from(year).ok()?]);
    }
    list_entries(years)
        .ok()?
        .into_iter()
        .map(|year| u32::try_from(year.as_u64()?).ok())
        .collect()
}

fn variants(data: &GameData, item: u32, group: u32) -> Vec<(u32, Option<u32>, u32)> {
    if group == 0 {
        return Vec::new();
    }
    let legacy = data.legacy_love_letters.get(&item);
    let years = match legacy {
        Some(letter) if letter.ship_group_id == group => vec![letter.year],
        Some(_) => return Vec::new(),
        None => data
            .gameset("loveletter_item_old_year")
            .and_then(|setting| allowed_years(setting.description.as_ref()?, item))
            .unwrap_or_default(),
    };
    let Some(rows) = data
        .gameset("loveletter_item_new")
        .and_then(|setting| list_entries(setting.description.as_ref()?).ok())
    else {
        return Vec::new();
    };
    years
        .into_iter()
        .filter_map(|year| {
            let new_item = rows.iter().find_map(|row| {
                (entry(row, 0) == Some(year))
                    .then(|| entry(row, 1))
                    .flatten()
            })?;
            let letter_id = data.love_letter_content.iter().find_map(|(&id, row)| {
                (row.year == year
                    && row.ship_group == group
                    && row.love_item.contains(&new_item)
                    && (legacy.is_some() || row.love_item.contains(&item)))
                .then_some(id)
            });
            (letter_id.is_some() || legacy.is_some()).then_some((year, letter_id, new_item))
        })
        .collect()
}

fn remaining_group(mailbox: Option<&Mailbox>, bag: &Sc15001, item: u32, group: u32) -> usize {
    let used = mailbox
        .and_then(|mailbox| mailbox.used_letter_groups.get(&item)?.get(&group))
        .copied()
        .unwrap_or_default();
    let received = mailbox
        .and_then(|mailbox| mailbox.received_letter_groups.get(&item)?.get(&group))
        .copied()
        .unwrap_or_default();
    bag.item_misc_list
        .iter()
        .filter(|row| row.id == item && row.data == group)
        .count()
        .saturating_add(received)
        .saturating_sub(used)
}

fn snapshot_inventory(ctx: &Ctx<'_>) -> Option<(Inventory, Sc15001)> {
    let snapshot = ctx.snapshot?;
    let bag = snapshot.payload(15001)?;
    Some((Inventory::starting(snapshot)?, Sc15001::decode(bag).ok()?))
}

fn owned(
    doc: &PlayerDocument,
    base: &Inventory,
    bag: &Sc15001,
    item: u32,
    group: u32,
    grouped: bool,
) -> bool {
    base.effective(&doc.inventory.clone().unwrap_or_default())
        .balance(DropKind::Item, item)
        > 0
        && (!grouped
            || doc
                .letter_count(item, group)
                .unwrap_or_else(|| remaining_group(doc.mailbox.as_ref(), bag, item, group))
                > 0)
}

fn repaired_content(data: &GameData, letter_id: Option<u32>) -> Result<String, u32> {
    letter_id
        .and_then(|id| letter_text(id, &data.love_letter_texts, &data.love_letter_content))
        .map(str::to_owned)
        .ok_or(7)
}

pub fn check(ctx: &Ctx<'_>, commander: Commander, req: Cs30016) -> Option<Sc30017> {
    let data = ctx.gamedata?;
    let (base, bag) = snapshot_inventory(ctx)?;
    let grouped = !data.legacy_love_letters.contains_key(&req.item_id);
    ctx.player_state?.read(Some(commander.0), |doc| Sc30017 {
        years: if owned(doc, &base, &bag, req.item_id, req.groupid, grouped) {
            variants(data, req.item_id, req.groupid)
                .into_iter()
                .map(|(year, _, _)| year)
                .collect()
        } else {
            Vec::new()
        },
    })
}

fn store_repair(
    doc: &mut PlayerDocument,
    base: &Inventory,
    item: u32,
    group: Option<u32>,
    now: u32,
    mut mail: MailSimpleInfo,
) -> Result<(), u32> {
    let ledger: Ledger = base
        .spend(
            &doc.inventory.clone().unwrap_or_default(),
            &[Cost {
                kind: DropKind::Item,
                id: item,
                count: 1,
            }],
        )
        .map_err(|_| 7_u32)?;
    let mailbox = doc.mailbox.get_or_insert_with(Default::default);
    mail.id = mailbox.next_id(now).ok_or(6_u32)?;
    mailbox.archive.insert(mail.id, mail.encode_to_vec());
    if let Some(group) = group {
        *mailbox
            .used_letter_groups
            .entry(item)
            .or_default()
            .entry(group)
            .or_default() += 1;
    }
    doc.inventory = Some(ledger);
    Ok(())
}

pub fn repair(ctx: &Ctx<'_>, commander: Commander, req: Cs30018) -> Option<Sc30019> {
    let data = ctx.gamedata?;
    let (base, bag) = snapshot_inventory(ctx)?;
    let legacy = data.legacy_love_letters.get(&req.item_id);
    let group = req
        .groupid
        .filter(|&group| group != 0)
        .or_else(|| legacy.map(|row| row.ship_group_id))
        .unwrap_or_default();
    let variants = variants(data, req.item_id, group);
    let selected = match req.year.filter(|&year| year != 0) {
        Some(year) => variants.into_iter().find(|row| row.0 == year),
        None if variants.len() == 1 => variants.into_iter().next(),
        None => None,
    };
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let (year, letter_id, new_item) = selected.ok_or(7_u32)?;
        let grouped = legacy.is_none();
        if !owned(doc, &base, &bag, req.item_id, group, grouped) {
            return Err(7);
        }
        let content = repaired_content(data, letter_id)?;
        let now = ctx.clock.unix_seconds();
        let mail = MailSimpleInfo {
            id: 0,
            date: now,
            title: format!("{year} \u{5e74}\u{306e}\u{30e9}\u{30d6}\u{30ec}\u{30bf}\u{30fc}"),
            content,
            attachment_list: vec![Dropinfo {
                r#type: 19,
                id: new_item,
                number: group,
            }],
        };
        store_repair(doc, &base, req.item_id, grouped.then_some(group), now, mail)
    })?;
    Some(Sc30019 {
        ret: match result {
            Ok(()) => 0,
            Err(crate::player::store::StoreError::Rejected(code)) => code,
            Err(crate::player::store::StoreError::Persist(_)) => 7,
        },
        drop_list: Vec::new(),
    })
}

pub(crate) fn project_bag(payload: &[u8], mailbox: &Mailbox) -> Option<Vec<u8>> {
    let mut message = WireMessage::parse(payload)?;
    for (&id, groups) in &mailbox.received_letter_groups {
        for (&data, &count) in groups {
            message
                .fields
                .extend((0..count).map(|_| crate::wire::WireField {
                    tag: 3,
                    value: WireValue::LengthDelimited(Itemmisc { id, data }.encode_to_vec()),
                }));
        }
    }
    let mut used = mailbox.used_letter_groups.clone();
    message.fields.retain(|field| {
        if field.tag == 3
            && let WireValue::LengthDelimited(bytes) = &field.value
            && let Ok(row) = Itemmisc::decode(bytes.as_slice())
            && let Some(count) = used
                .get_mut(&row.id)
                .and_then(|groups| groups.get_mut(&row.data))
            && *count > 0
        {
            *count -= 1;
            return false;
        }
        true
    });
    Some(message.encode())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_item_years_use_both_array_and_single_year_config() {
        let rows = serde_json::json!([[44001, [2022, 2023]], [44002, 2024]]);
        assert_eq!(allowed_years(&rows, 44001), Some(vec![2022, 2023]));
        assert_eq!(allowed_years(&rows, 44002), Some(vec![2024]));
        assert_eq!(allowed_years(&rows, 44003), None);
    }

    #[test]
    #[ignore = "needs SHOKAKU_TEST_GAMEDATA"]
    fn jp_data_distinguishes_fixed_and_grouped_legacy_items() {
        let path =
            std::env::var_os("SHOKAKU_TEST_GAMEDATA").expect("SHOKAKU_TEST_GAMEDATA is not set");
        let data = GameData::load(std::path::PathBuf::from(path)).unwrap();
        assert_eq!(
            variants(&data, 44001, 10103),
            [(2022, Some(2022005), 44015), (2023, Some(2023005), 44016),]
        );
        assert_eq!(
            variants(&data, 44002, 10103),
            [(2024, Some(2024005), 44017)]
        );
        assert_eq!(
            variants(&data, 41004, 10103),
            [(2018, Some(2018003), 44011)]
        );
        assert!(variants(&data, 41004, 10104).is_empty());
    }

    #[test]
    fn repair_rejects_missing_letter_body_before_consuming_the_item() {
        let mut data = GameData::default();
        assert_eq!(repaired_content(&data, Some(2022005)), Err(7));
        assert_eq!(repaired_content(&data, None), Err(7));
        data.love_letter_texts.insert(2022005, "本文".into());
        assert_eq!(repaired_content(&data, Some(2022005)), Ok("本文".into()));
    }

    #[test]
    fn repair_saves_archive_and_consumes_only_the_selected_item_group() {
        let bag = Sc15001 {
            item_list: vec![Iteminfo {
                id: 44001,
                count: 2,
            }],
            item_misc_list: vec![
                Itemmisc {
                    id: 44001,
                    data: 100,
                },
                Itemmisc {
                    id: 44001,
                    data: 200,
                },
            ],
            ..Default::default()
        };
        let base =
            Inventory::import_packets(&Sc11003::default().encode_to_vec(), &bag.encode_to_vec())
                .unwrap();
        let mut doc = PlayerDocument::default();
        assert!(!owned(&doc, &base, &bag, 44001, 300, true));
        store_repair(
            &mut doc,
            &base,
            44001,
            Some(100),
            55,
            MailSimpleInfo {
                title: "Letter".into(),
                ..Default::default()
            },
        )
        .unwrap();
        let doc: PlayerDocument =
            serde_json::from_slice(&serde_json::to_vec(&doc).unwrap()).unwrap();
        assert!(!owned(&doc, &base, &bag, 44001, 100, true));
        assert!(owned(&doc, &base, &bag, 44001, 200, true));
        let mailbox = doc.mailbox.as_ref().unwrap();
        assert!(mailbox.valid());
        assert_eq!(
            MailSimpleInfo::decode(mailbox.archive[&55].as_slice())
                .unwrap()
                .title,
            "Letter"
        );
        let effective = base.effective(doc.inventory.as_ref().unwrap());
        let payload =
            crate::inventory::ledger::project_items(&bag.encode_to_vec(), &effective).unwrap();
        let projected =
            Sc15001::decode(project_bag(&payload, mailbox).unwrap().as_slice()).unwrap();
        assert_eq!(projected.item_list[0].count, 1);
        assert_eq!(
            projected.item_misc_list,
            [Itemmisc {
                id: 44001,
                data: 200
            }]
        );
    }
}
