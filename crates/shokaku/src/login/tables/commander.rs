use crate::{
    player::document::PlayerDocument,
    wire::{WireField, WireMessage, WireValue},
};
use std::collections::BTreeMap;

const COLUMNS: [(u32, &str); 7] = [
    (2, "commander"),
    (16, "commission_completion_count"),
    (19, "chat_room_id"),
    (26, "guild_wait_until"),
    (43, "oath_ship"),
    (46, "educate_character"),
    (48, "mail_storage_level"),
];

pub(super) fn columns(payload: &[u8]) -> BTreeMap<u32, &'static str> {
    let Some(message) = WireMessage::parse(payload) else {
        return Default::default();
    };
    COLUMNS
        .into_iter()
        .filter(|(tag, _)| {
            let mut values = message.repeated(*tag);
            let valid = values.next().is_some_and(|v| match *tag {
                2 => v.as_bytes().is_some_and(|b| std::str::from_utf8(b).is_ok()),
                48 => v.as_varint().is_some_and(|n| (1..=1000).contains(&n)),
                _ => v.as_varint().is_some_and(|n| u32::try_from(n).is_ok()),
            });
            valid && values.next().is_none()
        })
        .collect()
}

pub(super) fn import(doc: &mut PlayerDocument, payload: &[u8]) {
    let Some(message) = WireMessage::parse(payload) else {
        return;
    };
    for tag in columns(payload).into_keys() {
        if tag == 2 {
            let name = std::str::from_utf8(message.length_delimited(tag).unwrap()).unwrap();
            doc.commander
                .get_or_insert_with(Default::default)
                .name
                .get_or_insert_with(|| name.to_owned());
            continue;
        }
        let number = message.last_varint(tag).unwrap() as u32;
        match tag {
            16 => &mut doc.commission_completion_count,
            19 => &mut doc.chat_room_id,
            26 => &mut doc.guild_wait_until,
            43 => &mut doc.oath_ship,
            46 => &mut doc.educate_character,
            48 => &mut doc.mail_storage_level,
            _ => continue,
        }
        .get_or_insert(number);
    }
}

pub(super) fn field(doc: &PlayerDocument, column: &str) -> Option<Option<Vec<u8>>> {
    let (tag, _) = COLUMNS.iter().find(|(_, name)| *name == column)?;
    Some((|| {
        let value = match *tag {
            2 => WireValue::LengthDelimited(
                doc.commander.as_ref()?.name.as_ref()?.as_bytes().to_vec(),
            ),
            16 => WireValue::Varint(doc.commission_completion_count?.into()),
            19 => WireValue::Varint(doc.chat_room_id?.into()),
            26 => WireValue::Varint(doc.guild_wait_until?.into()),
            43 => WireValue::Varint(doc.oath_ship?.into()),
            46 => WireValue::Varint(doc.educate_character?.into()),
            48 => WireValue::Varint(doc.mail_storage_level?.into()),
            _ => return None,
        };
        Some(
            WireMessage {
                fields: vec![WireField { tag: *tag, value }],
            }
            .encode(),
        )
    })())
}
