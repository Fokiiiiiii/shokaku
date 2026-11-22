use super::roster::Roster;
use super::snapshot::Snapshot;
use crate::{
    inventory,
    player::document::PlayerDocument,
    protocol::{Frame, encode_frame},
};
use shokaku_core::wire::{WireField, WireMessage, WireValue};

pub fn project(
    snapshot: &Snapshot,
    id: u32,
    frame: &Frame,
    doc: &PlayerDocument,
    now: u32,
) -> Option<Vec<u8>> {
    if snapshot.id != id
        || frame.packet_id != 11001
        || frame.marker != 0
        || WireMessage::parse(&frame.payload)?.last_varint(1).is_none()
    {
        return None;
    }
    let roster = Roster::new(snapshot, doc);
    let inventory = if let Some(ledger) = &doc.inventory {
        if ledger.deltas.is_empty() {
            None
        } else {
            let resources = &snapshot
                .frames
                .iter()
                .find(|f| f.packet_id == 11003)?
                .payload;
            let items = &snapshot
                .frames
                .iter()
                .find(|f| f.packet_id == 15001)?
                .payload;
            Some(inventory::Inventory::from_login(resources, items)?.effective(ledger))
        }
    } else {
        None
    };
    let mut output = Vec::new();
    for original in &snapshot.frames {
        let mut payload = original.payload.clone();
        if matches!(original.packet_id, 12001 | 12010) {
            payload = ships(&payload, &roster)?;
        }
        if matches!(original.packet_id, 11000 | 11002) {
            let mut message = WireMessage::parse(&payload)?;
            message.set_varint(1, u64::from(now));
            payload = message.encode();
        }
        if original.packet_id == 12101
            && let Some(groups) = &doc.fleet_groups
        {
            payload = crate::fleet::snapshot_payload(&payload, groups)?;
        }
        if original.packet_id == 11003 {
            if let Some(inv) = &inventory {
                payload = inventory::project_resources(&payload, inv)?;
            }
            if let Some(name) = doc.commander.as_ref().and_then(|c| c.name.as_ref()) {
                let mut m = WireMessage::parse(&payload)?;
                m.set_length_delimited(2, name.as_bytes().to_vec());
                payload = m.encode();
            }
            if let Some(setting) = &doc.random_flagship {
                let mut m = WireMessage::parse(&payload)?;
                m.set_varint(41, u64::from(setting.mode));
                payload = m.encode();
            }
        }
        if original.packet_id == 17001 && !doc.ship_likes.is_empty() {
            let mut message = WireMessage::parse(&payload)?;
            for field in &mut message.fields {
                if field.tag != 3 {
                    continue;
                }
                if let WireValue::LengthDelimited(bytes) = &mut field.value {
                    let mut ship = WireMessage::parse(bytes)?;
                    if ship
                        .last_varint(1)
                        .and_then(|id| u32::try_from(id).ok())
                        .is_some_and(|id| doc.ship_likes.contains(&id))
                    {
                        ship.set_varint(3, 1);
                        *bytes = ship.encode();
                    }
                }
            }
            payload = message.encode();
        }
        if original.packet_id == 15001
            && let Some(inv) = &inventory
        {
            payload = inventory::project_items(&payload, inv)?;
        }
        output.extend(encode_frame(
            original.packet_id,
            frame.packet_index,
            &payload,
        )?);
    }
    Some(output)
}

fn ships(payload: &[u8], roster: &Roster<'_>) -> Option<Vec<u8>> {
    let mut message = WireMessage::parse(payload)?;
    for field in &mut message.fields {
        if field.tag != 1 {
            continue;
        }
        let Some(bytes) = field.value.as_bytes() else {
            continue;
        };
        let mut ship = WireMessage::parse(bytes)?;
        let Some(id) = ship.last_varint(1).and_then(|v| u32::try_from(v).ok()) else {
            continue;
        };
        if let Some(view) = roster.ship(id) {
            if let Some(value) = view.locked {
                ship.set_varint(8, u64::from(value));
            }
            if let Some(name) = view.name_override {
                ship.set_length_delimited(17, name.as_bytes().to_vec());
                ship.set_varint(18, u64::from(view.rename_time));
            }
            if let Some(value) = view.preference {
                ship.set_varint(20, u64::from(value));
            }
            if let Some(skin_id) = view.skin_id {
                let skin_shadow = view.skin_shadow.unwrap_or_default();
                if skin_shadow == 0 {
                    ship.set_varint(15, u64::from(skin_id));
                } else {
                    let mut found = false;
                    for f in &mut ship.fields {
                        if f.tag == 24
                            && let WireValue::LengthDelimited(bytes) = &mut f.value
                        {
                            let mut kv = WireMessage::parse(bytes)?;
                            if kv.last_varint(1) == Some(u64::from(skin_shadow)) {
                                kv.set_varint(2, u64::from(skin_id));
                                *bytes = kv.encode();
                                found = true;
                            }
                        }
                    }
                    if !found {
                        let mut kv = WireMessage::default();
                        kv.set_varint(1, u64::from(skin_shadow));
                        kv.set_varint(2, u64::from(skin_id));
                        ship.fields.push(WireField {
                            tag: 24,
                            value: WireValue::LengthDelimited(kv.encode()),
                        });
                    }
                }
            }
            if let Some(phantoms) = view.phantoms {
                ship.fields.retain(|field| field.tag != 25);
                for shadow in phantoms {
                    ship.fields.push(WireField {
                        tag: 25,
                        value: WireValue::Varint(u64::from(shadow)),
                    });
                }
            }
        }
        field.value = WireValue::LengthDelimited(ship.encode());
    }
    Some(message.encode())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        login::Region,
        player::document::{ShipProgress, ShipSkin},
    };
    use prost::Message;
    use shokaku_core::proto::{Sc12001, Shipinfo};
    use std::collections::BTreeSet;

    fn timestamp(snapshot: &Snapshot) -> u32 {
        snapshot
            .frames
            .iter()
            .find(|frame| frame.packet_id == 11000)
            .and_then(|frame| WireMessage::parse(&frame.payload))
            .and_then(|message| message.last_varint(1))
            .and_then(|value| u32::try_from(value).ok())
            .unwrap()
    }

    #[test]
    fn projection_tags_do_not_overlap() {
        let projections: &[&[(u16, u32)]] = &[
            &[(11003, 2)],
            &[(11003, 5)],
            &[(11003, 41)],
            &[(15001, 1)],
            &[(12101, 1)],
            &[(12001, 1), (12010, 1)],
            &[(17001, 3)],
        ];
        let mut tags = BTreeSet::new();
        for projection in projections {
            for tag in *projection {
                assert!(tags.insert(*tag));
            }
        }
    }

    #[test]
    fn ship_projection_preserves_fields_and_order() {
        let ship = Shipinfo {
            id: 7,
            skin_id: 12,
            ..Default::default()
        };
        let source = Sc12001 {
            shiplist: vec![ship],
        }
        .encode_to_vec();
        let mut outer = WireMessage::parse(&source).unwrap();
        outer.fields.insert(
            0,
            WireField {
                tag: 77,
                value: WireValue::Varint(99),
            },
        );
        let mut doc = PlayerDocument::default();
        doc.ship_locks.insert(7, true);
        doc.ship_names.insert(
            7,
            ShipProgress {
                name: "name".into(),
                rename_time: 123,
            },
        );
        doc.ship_preferences.insert(7, 1);
        doc.ship_skins.insert(
            7,
            ShipSkin {
                skin_id: 42,
                skin_shadow: 2,
            },
        );
        let snapshot = Snapshot {
            id: 1,
            frames: vec![Frame {
                marker: 0,
                packet_id: 12001,
                packet_index: 0,
                payload: outer.encode(),
            }],
            owned_ship_ids: BTreeSet::from([7]),
            ship_rename_info: Default::default(),
        };
        let roster = Roster::new(&snapshot, &doc);
        let result =
            WireMessage::parse(&ships(&snapshot.frames[0].payload, &roster).unwrap()).unwrap();
        assert_eq!(result.fields[0], outer.fields[0]);
        let nested = WireMessage::parse(result.length_delimited(1).unwrap()).unwrap();
        assert_eq!(nested.last_varint(8), Some(1));
        assert_eq!(nested.last_varint(18), Some(123));
        assert_eq!(nested.last_varint(20), Some(1));
        let shadow = WireMessage::parse(nested.length_delimited(24).unwrap()).unwrap();
        assert_eq!(shadow.last_varint(1), Some(2));
        assert_eq!(shadow.last_varint(2), Some(42));
    }

    #[test]
    fn projects_inventory_and_commander_with_unknown_fields() {
        use crate::inventory::{Delta, DropKind, Ledger};
        use crate::player::document::Commander;
        use shokaku_core::proto::{Iteminfo, Resource, Sc11003, Sc15001};
        use std::collections::BTreeMap;
        let mut player = Sc11003 {
            name: "old".into(),
            ..Default::default()
        };
        player.resource_list.push(Resource { r#type: 1, num: 10 });
        let bag = Sc15001 {
            item_list: vec![Iteminfo { id: 8, count: 5 }],
            ..Default::default()
        };
        let mut resource_wire = WireMessage::parse(&player.encode_to_vec()).unwrap();
        resource_wire.fields.insert(
            0,
            WireField {
                tag: 99,
                value: WireValue::Varint(77),
            },
        );
        let frames = vec![
            Frame {
                marker: 0,
                packet_id: 11003,
                packet_index: 0,
                payload: resource_wire.encode(),
            },
            Frame {
                marker: 0,
                packet_id: 15001,
                packet_index: 0,
                payload: bag.encode_to_vec(),
            },
        ];
        let snapshot = Snapshot {
            id: 1,
            frames,
            owned_ship_ids: BTreeSet::new(),
            ship_rename_info: BTreeMap::new(),
        };
        let doc = PlayerDocument {
            commander: Some(Commander {
                name: Some("new".into()),
                renamed_at: 0,
            }),
            inventory: Some(Ledger {
                deltas: vec![
                    Delta {
                        kind: DropKind::Resource,
                        id: 1,
                        amount: -3,
                    },
                    Delta {
                        kind: DropKind::Item,
                        id: 8,
                        amount: 2,
                    },
                ],
            }),
            ..Default::default()
        };
        let request = Frame {
            marker: 0,
            packet_id: 11001,
            packet_index: 4,
            payload: vec![8, 1],
        };
        let output = project(&snapshot, 1, &request, &doc, 0).unwrap();
        let mut reader = output.as_slice();
        let player = crate::protocol::read_frame(&mut reader).unwrap().unwrap();
        let wire = WireMessage::parse(&player.payload).unwrap();
        assert_eq!(wire.fields[0], resource_wire.fields[0]);
        let player = Sc11003::decode(player.payload.as_slice()).unwrap();
        assert_eq!(player.name, "new");
        assert_eq!(player.resource_list[0].num, 7);
        let bag = crate::protocol::read_frame(&mut reader).unwrap().unwrap();
        assert_eq!(
            Sc15001::decode(bag.payload.as_slice()).unwrap().item_list[0].count,
            7
        );
    }

    #[test]
    fn empty_document_matches_fixture_bytes() {
        let Ok(path) = std::env::var("SHOKAKU_TEST_SNAPSHOT_FILE") else {
            return;
        };
        let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
        let request = Frame {
            marker: 0,
            packet_id: 11001,
            packet_index: 7,
            payload: vec![8, 1],
        };
        let actual = project(
            &snapshot,
            190001,
            &request,
            &PlayerDocument::default(),
            timestamp(&snapshot),
        )
        .unwrap();
        let mut expected = Vec::new();
        for frame in &snapshot.frames {
            expected.extend(encode_frame(frame.packet_id, 7, &frame.payload).unwrap());
        }
        assert_eq!(actual, expected);
    }

    #[test]
    fn projects_current_time_into_both_login_time_frames() {
        let source = Snapshot {
            id: 1,
            frames: vec![
                Frame {
                    marker: 0,
                    packet_id: 11000,
                    packet_index: 0,
                    payload: WireMessage::default().encode(),
                },
                Frame {
                    marker: 0,
                    packet_id: 11002,
                    packet_index: 0,
                    payload: WireMessage::default().encode(),
                },
                Frame {
                    marker: 0,
                    packet_id: 11003,
                    packet_index: 0,
                    payload: vec![0x08, 0x01],
                },
            ],
            owned_ship_ids: BTreeSet::new(),
            ship_rename_info: Default::default(),
        };
        let request = Frame {
            marker: 0,
            packet_id: 11001,
            packet_index: 9,
            payload: vec![0x08, 0x01],
        };
        for doc in [
            PlayerDocument::default(),
            PlayerDocument {
                ship_locks: [(7, true)].into(),
                ..Default::default()
            },
        ] {
            let bytes = project(&source, 1, &request, &doc, 123456).unwrap();
            let mut reader = bytes.as_slice();
            for expected_id in [11000, 11002, 11003] {
                let frame = crate::protocol::read_frame(&mut reader).unwrap().unwrap();
                assert_eq!(frame.packet_id, expected_id);
                if matches!(expected_id, 11000 | 11002) {
                    assert_eq!(
                        WireMessage::parse(&frame.payload).unwrap().last_varint(1),
                        Some(123456)
                    );
                } else {
                    assert_eq!(frame.payload, [0x08, 0x01]);
                }
            }
        }
    }
}
