use super::*;

#[test]
fn shadow_skin_projection_preserves_independent_selections() {
    use shokaku_core::proto::Kvdata;
    let ship = Shipinfo {
        id: 7,
        skin_id: 10,
        skin_shadow_list: vec![Kvdata { key: 1, value: 11 }],
        ..Default::default()
    };
    let payload = Sc12001 {
        shiplist: vec![ship],
    }
    .encode_to_vec();
    let snapshot = Snapshot {
        ship_index: Default::default(),
        inventory: Default::default(),
        region: Region::Jp,
        id: 1,
        frames: vec![Frame {
            marker: 0,
            packet_id: 12001,
            packet_index: 0,
            payload: payload.clone(),
        }],
        owned_ship_ids: [7].into(),
        ship_rename_info: Default::default(),
    };
    let mut doc = PlayerDocument::default();
    doc.ship_skins.insert(
        7,
        ShipSkin {
            skin_id: 20,
            skin_shadow: 0,
        },
    );
    doc.ship_shadow_skins.insert(7, [(1, 21), (4, 24)].into());
    let roster = Roster::new(&snapshot, None, &doc);
    let projected = Sc12001::decode(ships(&payload, &roster, None).unwrap().as_slice()).unwrap();
    let ship = &projected.shiplist[0];
    assert_eq!(ship.skin_id, 20);
    assert_eq!(
        ship.skin_shadow_list,
        vec![Kvdata { key: 1, value: 21 }, Kvdata { key: 4, value: 24 }]
    );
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
        ship_index: Default::default(),
        inventory: Default::default(),
        region: crate::login::Region::Jp,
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
    let roster = Roster::new(&snapshot, None, &doc);
    let result =
        WireMessage::parse(&ships(&snapshot.frames[0].payload, &roster, None).unwrap()).unwrap();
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
    use crate::inventory::ledger::{Delta, DropKind, Ledger};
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
        ship_index: Default::default(),
        inventory: Default::default(),
        region: crate::login::Region::Jp,
        id: 1,
        frames,
        owned_ship_ids: BTreeSet::new(),
        ship_rename_info: BTreeMap::new(),
    };
    let doc = PlayerDocument {
        commander: Some(Commander {
            name: Some("new".into()),
            renamed_at: 0,
            ..Commander::default()
        }),
        inventory: Some(Ledger {
            current: None,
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
    let mut snapshot = Snapshot::for_tests();
    let month = crate::minigame::game_room_settlement::month(timestamp(&snapshot), "JP") % 12 + 1;
    for frame in &mut snapshot.frames {
        if frame.packet_id == 16200 {
            let mut shop = WireMessage::parse(&frame.payload).unwrap();
            shop.set_varint(4, u64::from(month));
            frame.payload = shop.encode();
        }
    }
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
        let payload = if frame.packet_id == 11000 {
            let mut message = WireMessage::parse(&frame.payload).unwrap();
            message.set_varint(2, u64::from(crate::login::monday_reference(Region::Jp)));
            message.encode()
        } else {
            frame.payload.clone()
        };
        expected.extend(encode_frame(frame.packet_id, 7, &payload).unwrap());
    }
    assert_eq!(actual, expected);
}

#[test]
fn projects_current_time_into_both_login_time_frames() {
    let source = Snapshot {
        ship_index: Default::default(),
        inventory: Default::default(),
        region: crate::login::Region::Jp,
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

#[test]
fn projects_regional_fixed_monday_reference_in_both_time_packets() {
    let request = Frame {
        marker: 0,
        packet_id: 11001,
        packet_index: 9,
        payload: vec![8, 1],
    };
    for (region, reference) in [
        (Region::Jp, 1_606_057_200u32),
        (Region::Kr, 1_606_057_200),
        (Region::Cn, 1_606_060_800),
        (Region::Tw, 1_606_060_800),
        (Region::En, 1_606_114_800),
    ] {
        let snapshot = Snapshot {
            ship_index: Default::default(),
            inventory: Default::default(),
            region,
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
                    payload: vec![8, 1],
                },
            ],
            owned_ship_ids: BTreeSet::new(),
            ship_rename_info: Default::default(),
        };
        for now in [1_700_000_000, 1_800_000_000] {
            let output = project(&snapshot, 1, &request, &PlayerDocument::default(), now).unwrap();
            let mut input = output.as_slice();
            for id in [11000, 11002] {
                let frame = crate::protocol::read_frame(&mut input).unwrap().unwrap();
                assert_eq!(frame.packet_id, id);
                let body = WireMessage::parse(&frame.payload).unwrap();
                assert_eq!(body.last_varint(1), Some(u64::from(now)));
                assert_eq!(body.last_varint(2), Some(u64::from(reference)));
            }
        }
    }
}
