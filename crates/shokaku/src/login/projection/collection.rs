use super::Projection;
use crate::player::document::PlayerDocument;
use prost::Message;
use shokaku_core::wire::{WireField, WireMessage, WireValue};

impl Projection<'_> {
    pub(super) fn collection(
        &self,
        mut payload: Vec<u8>,
        roster: &super::Roster<'_>,
    ) -> Option<Vec<u8>> {
        let doc = self.doc;
        let data = self.data;
        if let Some(data) = data {
            payload = crate::ship::collection::project_groups(&payload, roster, data)?;
        }
        crate::ship::collection_rows::append_new_awards(
            &mut payload,
            doc.collection_award_rows.as_ref(),
        );
        if !doc.ship_likes.is_empty()
            || !doc.oath_groups.is_empty()
            || !doc.collection_awards.is_empty()
            || doc
                .ship_collection
                .as_ref()
                .is_some_and(|state| !state.awards.is_empty())
        {
            let mut message = WireMessage::parse(&payload)?;
            project_group_flags(&mut message, doc)?;
            project_legacy_awards(&mut message, doc)?;
            payload = message.encode();
            if let Some(state) = &doc.ship_collection {
                payload = collection_awards(&payload, &state.awards)?;
            }
        }
        if let Some(state) = &doc.p17_social {
            payload = crate::ship::p17_social::project_progress(&payload, state)?;
        }
        let claims = doc
            .p17_social
            .iter()
            .flat_map(|state| &state.trophy_claims)
            .chain(
                doc.social_extra_packets
                    .iter()
                    .flat_map(|state| &state.trophy_claims),
            )
            .map(|(&id, &timestamp)| (id, timestamp))
            .collect::<std::collections::BTreeMap<_, _>>();
        if !claims.is_empty() {
            payload = project_trophy_claims(&payload, claims)?;
        }
        doc.append_trophies(&mut payload);
        Some(payload)
    }
}

fn project_group_flags(message: &mut WireMessage, doc: &PlayerDocument) -> Option<()> {
    for field in &mut message.fields {
        if field.tag != 3 {
            continue;
        }
        if let WireValue::LengthDelimited(bytes) = &mut field.value {
            let mut ship = WireMessage::parse(bytes)?;
            if let Some(id) = ship.last_varint(1).and_then(|id| u32::try_from(id).ok()) {
                if doc.ship_likes.contains(&id) {
                    ship.set_varint(3, 1);
                }
                if doc.oath_groups.contains(&id) {
                    ship.set_varint(5, 1);
                }
                *bytes = ship.encode();
            }
        }
    }
    Some(())
}

fn project_legacy_awards(message: &mut WireMessage, doc: &PlayerDocument) -> Option<()> {
    for (&id, &claimed) in &doc.collection_awards {
        let mut found = false;
        for field in &mut message.fields {
            if field.tag != 4 {
                continue;
            }
            if let WireValue::LengthDelimited(bytes) = &mut field.value {
                let mut award = WireMessage::parse(bytes)?;
                if award.last_varint(1) == Some(u64::from(id)) {
                    let existing: std::collections::BTreeSet<u32> = award
                        .repeated(2)
                        .filter_map(|value| {
                            value
                                .as_varint()
                                .and_then(|index| u32::try_from(index).ok())
                        })
                        .collect();
                    for index in 1..=claimed {
                        if !existing.contains(&index) {
                            award.fields.push(WireField {
                                tag: 2,
                                value: WireValue::Varint(u64::from(index)),
                            });
                        }
                    }
                    *bytes = award.encode();
                    found = true;
                    break;
                }
            }
        }
        if !found {
            let mut award = WireMessage::default();
            award.set_varint(1, u64::from(id));
            for index in 1..=claimed {
                award.fields.push(WireField {
                    tag: 2,
                    value: WireValue::Varint(u64::from(index)),
                });
            }
            message.fields.push(WireField {
                tag: 4,
                value: WireValue::LengthDelimited(award.encode()),
            });
        }
    }
    Some(())
}

pub(super) fn collection_awards(
    payload: &[u8],
    awards: &std::collections::BTreeMap<u32, u32>,
) -> Option<Vec<u8>> {
    if awards.is_empty() {
        return Some(payload.to_vec());
    }
    let mut message = WireMessage::parse(payload)?;
    let mut combined = std::collections::BTreeMap::<u32, Vec<u32>>::new();
    for field in message.fields.iter().filter(|field| field.tag == 4) {
        let WireValue::LengthDelimited(bytes) = &field.value else {
            continue;
        };
        let Some(info) = WireMessage::parse(bytes) else {
            continue;
        };
        let Some(id) = info
            .last_varint(1)
            .and_then(|value| u32::try_from(value).ok())
        else {
            continue;
        };
        let indexes = info
            .fields
            .iter()
            .filter(|field| field.tag == 2)
            .filter_map(|field| match field.value {
                WireValue::Varint(value) => u32::try_from(value).ok(),
                _ => None,
            });
        combined.entry(id).or_default().extend(indexes);
    }
    for (id, index) in awards {
        let indexes = combined.entry(*id).or_default();
        if !indexes.contains(index) {
            indexes.push(*index);
        }
        indexes.sort_unstable();
    }
    message.fields.retain(|field| field.tag != 4);
    for (id, indexes) in combined {
        let mut award = WireMessage::default();
        award.set_varint(1, u64::from(id));
        for index in indexes {
            award.fields.push(WireField {
                tag: 2,
                value: WireValue::Varint(u64::from(index)),
            });
        }
        message.fields.push(WireField {
            tag: 4,
            value: WireValue::LengthDelimited(award.encode()),
        });
    }
    Some(message.encode())
}

fn project_trophy_claims(
    payload: &[u8],
    mut claims: std::collections::BTreeMap<u32, u32>,
) -> Option<Vec<u8>> {
    let mut message = WireMessage::parse(payload)?;
    for field in message.fields.iter_mut().filter(|field| field.tag == 2) {
        if let WireValue::LengthDelimited(bytes) = &mut field.value {
            let mut medal = WireMessage::parse(bytes)?;
            if let Some(id) = medal.last_varint(1).and_then(|id| u32::try_from(id).ok())
                && let Some(timestamp) = claims.remove(&id)
            {
                medal.set_varint(3, u64::from(timestamp));
                *bytes = medal.encode();
            }
        }
    }
    for (id, timestamp) in claims {
        let medal = crate::proto::AchievementInfo {
            id,
            progress: 0,
            timestamp,
        };
        message.fields.push(WireField {
            tag: 2,
            value: WireValue::LengthDelimited(medal.encode_to_vec()),
        });
    }
    Some(message.encode())
}
