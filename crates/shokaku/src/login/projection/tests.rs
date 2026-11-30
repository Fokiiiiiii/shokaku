use super::{collection::collection_awards, ships::ships, *};
use shokaku_core::wire::{WireField, WireValue};

#[test]
fn collection_awards_merge_into_login_snapshot() {
    let original = crate::proto::Sc17001 {
        ship_award_list: vec![crate::proto::ShipStatisticsAward {
            id: 1,
            award_index: vec![1],
        }],
        daily_discuss: 5,
        ..crate::proto::Sc17001::default()
    }
    .encode_to_vec();
    let projected = collection_awards(&original, &[(1, 2), (3, 1)].into()).unwrap();
    let result = crate::proto::Sc17001::decode(projected.as_slice()).unwrap();
    assert_eq!(result.daily_discuss, 5);
    assert_eq!(
        result
            .ship_award_list
            .iter()
            .map(|award| (award.id, award.award_index.clone()))
            .collect::<Vec<_>>(),
        vec![(1, vec![1, 2]), (3, vec![1])]
    );
}

#[test]
fn technology_research_is_restored_in_the_login_frame() {
    let source = crate::proto::Sc63000 {
        refresh_list: Vec::new(),
        refresh_flag: 0,
        catchup: crate::proto::Technologycatchup {
            version: 1,
            target: 0,
            pursuings: Vec::new(),
        },
        queue: Vec::new(),
    }
    .encode_to_vec();
    let snapshot = Snapshot {
        region: crate::login::Region::Jp,
        id: 1,
        frames: vec![Frame {
            marker: 0,
            packet_id: 63000,
            packet_index: 0,
            payload: source,
        }],
        owned_ship_ids: BTreeSet::new(),
        ship_rename_info: BTreeMap::new(),
    };
    let doc = PlayerDocument {
        technology_research: Some(crate::fleet::technology_start::TechnologyResearchState {
            tech_id: 31,
            refresh_id: 4,
            finish_time: 21_601,
            queue: vec![
                crate::fleet::technology_queue_blueprint::ResearchQueueEntry {
                    id: 32,
                    finish_time: 10_801,
                },
            ],
            ..Default::default()
        }),
        ..Default::default()
    };
    let request = Frame {
        marker: 0,
        packet_id: 11001,
        packet_index: 8,
        payload: vec![8, 1],
    };
    let output = project(&snapshot, 1, &request, &doc, 1).unwrap();
    let frame = crate::protocol::read_frame(&mut output.as_slice())
        .unwrap()
        .unwrap();
    let state = crate::proto::Sc63000::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(
        state.refresh_list,
        [crate::proto::Technologyrefresh {
            id: 4,
            target: 0,
            technologys: vec![crate::proto::Technologyinfo {
                id: 31,
                time: 21_601,
            }],
        }]
    );
    assert_eq!(
        state.queue,
        [crate::proto::Technologyinfo {
            id: 32,
            time: 10_801,
        }]
    );
}
use crate::{
    login::Region,
    player::document::{ShipProgress, ShipSkin},
};
use prost::Message;
use shokaku_core::proto::{Sc12001, Shipinfo};
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn login_restores_saved_campaign_state() {
    use crate::proto::{ChapterAutoRecord, Sc13001, Sc13201};

    let snapshot = Snapshot {
        region: Region::Jp,
        id: 1,
        frames: [
            (13000, vec![8, 9]),
            (13001, Sc13001::default().encode_to_vec()),
            (13201, Sc13201::default().encode_to_vec()),
        ]
        .into_iter()
        .map(|(packet_id, payload)| Frame {
            marker: 0,
            packet_id,
            packet_index: 0,
            payload,
        })
        .collect(),
        owned_ship_ids: BTreeSet::new(),
        ship_rename_info: BTreeMap::new(),
    };
    let now = 172_800;
    let day = crate::meowfficer::economy::day(now, "JP");
    let doc = PlayerDocument {
        region: "JP".into(),
        chapter_repairs: Some((day, 2)),
        chapter_auto_records: [(101, 42)].into(),
        chapter_daily: Some((day, 3)),
        ..Default::default()
    };
    let request = Frame {
        marker: 0,
        packet_id: 11001,
        packet_index: 8,
        payload: vec![8, 1],
    };

    let output = project(&snapshot, 1, &request, &doc, now).unwrap();
    let mut bytes = output.as_slice();
    let session = crate::protocol::read_frame(&mut bytes).unwrap().unwrap();
    let progress = crate::protocol::read_frame(&mut bytes).unwrap().unwrap();
    let daily = crate::protocol::read_frame(&mut bytes).unwrap().unwrap();
    assert_eq!(
        [session.packet_id, progress.packet_id, daily.packet_id],
        [13000, 13001, 13201]
    );
    assert_eq!(
        WireMessage::parse(&session.payload).unwrap().last_varint(1),
        Some(2)
    );
    assert_eq!(
        Sc13001::decode(progress.payload.as_slice())
            .unwrap()
            .chapter_auto_record_list,
        [ChapterAutoRecord {
            r#type: 1,
            id: 101,
            seconds: 42
        }]
    );
    assert_eq!(
        Sc13201::decode(daily.payload.as_slice())
            .unwrap()
            .elite_expedition_count,
        3
    );
}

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
fn projects_configured_rename_cooldown() {
    let snapshot = Snapshot {
        region: Region::Jp,
        id: 1,
        frames: vec![Frame {
            marker: 0,
            packet_id: 11003,
            packet_index: 0,
            payload: crate::proto::Sc11003::default().encode_to_vec(),
        }],
        owned_ship_ids: BTreeSet::new(),
        ship_rename_info: BTreeMap::new(),
    };
    let request = Frame {
        marker: 0,
        packet_id: 11001,
        packet_index: 8,
        payload: vec![8, 0],
    };
    let doc = PlayerDocument {
        commander: Some(crate::player::document::Commander {
            renamed_at: 100,
            ..Default::default()
        }),
        ..Default::default()
    };
    let rules = crate::player::rename::RenameRules {
        cooldown: 60,
        ..Default::default()
    };
    let output = project_with_rules(&snapshot, 1, &request, &doc, 101, None, &rules).unwrap();
    let frame = crate::protocol::read_frame(&mut output.as_slice())
        .unwrap()
        .unwrap();
    let player = crate::proto::Sc11003::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(
        player
            .cd_list
            .iter()
            .find(|cd| cd.key == 1)
            .unwrap()
            .timestamp,
        160
    );
}

#[test]
fn game_room_push_override_replaces_only_the_login_sync_frame() {
    let base = crate::proto::Sc26120 {
        weekly_free: 1,
        monthly_ticket: 2,
        rooms: vec![],
        pay_coin_count: 3,
        first_enter: 0,
    };
    let replacement = crate::proto::Sc26120 {
        weekly_free: 4,
        monthly_ticket: 5,
        rooms: vec![],
        pay_coin_count: 6,
        first_enter: 1,
    };
    let snapshot = Snapshot {
        region: Region::Jp,
        id: 1,
        frames: vec![Frame {
            marker: 0,
            packet_id: 26120,
            packet_index: 0,
            payload: base.encode_to_vec(),
        }],
        owned_ship_ids: BTreeSet::new(),
        ship_rename_info: BTreeMap::new(),
    };
    let request = Frame {
        marker: 0,
        packet_id: 11001,
        packet_index: 8,
        payload: vec![8, 1],
    };
    let doc = PlayerDocument {
        game_room_push: Some(replacement.encode_to_vec()),
        ..Default::default()
    };
    let output = project(&snapshot, 1, &request, &doc, 0).unwrap();
    let frame = crate::protocol::read_frame(&mut output.as_slice())
        .unwrap()
        .unwrap();
    let actual = crate::proto::Sc26120::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(actual.weekly_free, 4);
    assert_eq!(actual.monthly_ticket, 5);
    assert_eq!(actual.pay_coin_count, 6);
    assert_eq!(actual.first_enter, 1);
}

#[test]
fn collection_projection_includes_saved_and_initial_ships() {
    let dir = std::env::temp_dir().join(format!("projection-collection-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for (name, value) in [
        ("gameset", "{}"),
        ("item_data_statistics", "{}"),
        (
            "ship_data_statistics",
            r#"{"10":{"name":"A","nationality":1},"20":{"name":"B","nationality":1}}"#,
        ),
        (
            "ship_data_template",
            r#"{"10":{"group_type":1},"20":{"group_type":7}}"#,
        ),
        ("ship_skin_template", "{}"),
    ] {
        std::fs::write(dir.join(format!("{name}.json")), value).unwrap();
    }
    let data = crate::player::gamedata::GameData::load(&dir).unwrap();
    let initial = crate::proto::Shipinfo {
        id: 1,
        template_id: 10,
        level: 2,
        intimacy: 5000,
        ..Default::default()
    };
    let added = crate::proto::Shipinfo {
        id: 2,
        template_id: 20,
        level: 1,
        intimacy: 5000,
        ..Default::default()
    };
    let snapshot = Snapshot {
        region: Region::Jp,
        id: 1,
        frames: vec![
            Frame {
                marker: 0,
                packet_id: 12001,
                packet_index: 0,
                payload: crate::proto::Sc12001 {
                    shiplist: vec![initial],
                }
                .encode_to_vec(),
            },
            Frame {
                marker: 0,
                packet_id: 17001,
                packet_index: 0,
                payload: crate::proto::Sc17001::default().encode_to_vec(),
            },
        ],
        owned_ship_ids: BTreeSet::from([1]),
        ship_rename_info: Default::default(),
    };
    let mut doc = PlayerDocument::default();
    doc.regular_build_exchange_ships
        .insert(2, added.encode_to_vec());
    let request = Frame {
        marker: 0,
        packet_id: 11001,
        packet_index: 0,
        payload: vec![8, 1],
    };
    let result = project_with_data(
        &snapshot,
        1,
        &request,
        &doc,
        0,
        None,
        &Default::default(),
        Some(&data),
    )
    .unwrap();
    let mut input = result.as_slice();
    let mut groups = BTreeSet::new();
    while let Some(frame) = crate::protocol::read_frame(&mut input).unwrap() {
        if frame.packet_id == 17001 {
            groups.extend(
                crate::proto::Sc17001::decode(frame.payload.as_slice())
                    .unwrap()
                    .ship_info_list
                    .into_iter()
                    .map(|entry| entry.id),
            );
        }
    }
    assert_eq!(groups, BTreeSet::from([1, 7]));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn imported_ship_state_allows_sync_after_receiving_a_built_ship() {
    use super::super::new_account::{NewAccount, generate_created_without_data};
    use crate::proto::{Sc12001, Shipinfo};
    use crate::protocol::read_frame;

    let mut original = generate_created_without_data(
        NewAccount {
            name: "Commander".into(),
            ship_id: 301051,
            account_id: 1,
            now: 1_700_000_000,
        },
        Region::Jp,
    )
    .unwrap();
    let first = original
        .frames
        .iter_mut()
        .find(|frame| frame.packet_id == 12001)
        .unwrap();
    let mut ships = WireMessage::parse(&first.payload).unwrap();
    let WireValue::LengthDelimited(bytes) = &mut ships.fields[0].value else {
        panic!("missing ship");
    };
    let mut ship = WireMessage::parse(bytes).unwrap();
    ship.remove(7);
    ship.set_length_delimited(7, vec![8, 0, 16, 1]);
    *bytes = ship.encode();
    first.payload = ships.encode();
    let path = std::env::temp_dir().join(format!("projection-imported-{}", std::process::id()));
    let fixture: Vec<u8> = original
        .frames
        .iter()
        .flat_map(|frame| {
            encode_frame(frame.packet_id, frame.packet_index, &frame.payload).unwrap()
        })
        .collect();
    std::fs::write(&path, fixture).unwrap();
    let snapshot = Snapshot::load(&path, Region::Jp, 1).unwrap();
    std::fs::remove_file(path).unwrap();
    let added = Shipinfo {
        id: 4,
        template_id: 301051,
        ..Default::default()
    };
    let mut doc = PlayerDocument::default();
    doc.regular_build_exchange_ships
        .insert(4, added.encode_to_vec());
    let request = Frame {
        marker: 0,
        packet_id: 11001,
        packet_index: 0,
        payload: vec![8, 0],
    };
    let output = project(&snapshot, 1, &request, &doc, 1_700_000_000).unwrap();
    let mut input = output.as_slice();
    let mut ships = Vec::new();
    while let Some(frame) = read_frame(&mut input).unwrap() {
        if matches!(frame.packet_id, 12001 | 12010) {
            ships.extend(Sc12001::decode(frame.payload.as_slice()).unwrap().shiplist);
        }
        if frame.packet_id == 11002 {
            assert_eq!(
                WireMessage::parse(&frame.payload).unwrap().last_varint(3),
                Some(4)
            );
        }
    }
    assert_eq!(
        ships.iter().map(|ship| ship.id).collect::<Vec<_>>(),
        [1, 2, 3, 4]
    );
}

#[test]
fn login_splits_oversized_ship_lists_without_losing_records() {
    let payload = WireMessage {
        fields: (0..4)
            .map(|id| WireField {
                tag: 1,
                value: WireValue::LengthDelimited(vec![id; 20_000]),
            })
            .collect(),
    }
    .encode();
    let mut output = Vec::new();
    encode_login_frame(&mut output, 12001, 1, &payload).unwrap();
    let mut input = output.as_slice();
    let first = crate::protocol::read_frame(&mut input).unwrap().unwrap();
    let second = crate::protocol::read_frame(&mut input).unwrap().unwrap();
    assert_eq!([first.packet_id, second.packet_id], [12001, 12010]);
    assert_eq!([first.payload, second.payload].concat(), payload);
    assert!(input.is_empty());
}

#[test]
fn login_sync_omits_retired_and_consumed_ships_and_reports_the_remaining_count() {
    use crate::proto::{Sc12001, Shipinfo};
    use crate::ship::grant::{self as ship_grant, GrantConfig};

    let ships: Vec<_> = (1..=3)
        .map(|id| Shipinfo {
            id,
            ..Default::default()
        })
        .collect();
    let snapshot = Snapshot {
        region: Region::Jp,
        id: 1,
        frames: [
            (11003, vec![0xb8, 1, 3]),
            (
                12001,
                Sc12001 {
                    shiplist: ships.clone(),
                }
                .encode_to_vec(),
            ),
            (11002, vec![0x18, 3]),
        ]
        .into_iter()
        .map(|(packet_id, payload)| Frame {
            marker: 0,
            packet_id,
            packet_index: 0,
            payload,
        })
        .collect(),
        owned_ship_ids: BTreeSet::from([1, 2, 3]),
        ship_rename_info: Default::default(),
    };
    let dir = std::env::temp_dir().join(format!("projection-retired-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for name in [
        "gameset",
        "item_data_statistics",
        "ship_data_statistics",
        "ship_skin_template",
    ] {
        std::fs::write(dir.join(format!("{name}.json")), "{}").unwrap();
    }
    for (name, value) in [
        ("ship_level", r#"{"125":{"level":125}}"#),
        ("intimacy_template", r#"{"7":{"upper_bound":20000}}"#),
    ] {
        std::fs::write(dir.join(format!("{name}.json")), value).unwrap();
    }
    let data = crate::player::gamedata::GameData::load(&dir).unwrap();
    std::fs::remove_dir_all(dir).unwrap();
    let mut grant = ship_grant::build(&data, &GrantConfig::default()).unwrap();
    let advanced_ship = ships[0].encode_to_vec();
    grant.ships = ships;
    let doc = PlayerDocument {
        retired_ships: BTreeSet::from([1]),
        ship_advancement: std::collections::BTreeMap::from([(1, advanced_ship)]),
        ship_advancement_removed: BTreeSet::from([2]),
        ..Default::default()
    };
    let request = Frame {
        marker: 0,
        packet_id: 11001,
        packet_index: 1,
        payload: vec![8, 0],
    };
    for grant in [None, Some(&grant)] {
        let bytes = project_with_grant(&snapshot, 1, &request, &doc, 0, grant).unwrap();
        let mut input = bytes.as_slice();
        let profile = crate::protocol::read_frame(&mut input).unwrap().unwrap();
        let ships = crate::protocol::read_frame(&mut input).unwrap().unwrap();
        let done = crate::protocol::read_frame(&mut input).unwrap().unwrap();
        assert_eq!(
            WireMessage::parse(&profile.payload)
                .unwrap()
                .last_varint(23),
            Some(1)
        );
        let ships = Sc12001::decode(ships.payload.as_slice()).unwrap().shiplist;
        assert_eq!(ships.iter().map(|ship| ship.id).collect::<Vec<_>>(), [3]);
        assert_eq!(
            WireMessage::parse(&done.payload).unwrap().last_varint(3),
            Some(1)
        );
    }
}

#[test]
fn grant_projection_replaces_ships_and_projects_overrides() {
    use crate::{
        player::gamedata::GameData,
        ship::grant::{self as ship_grant, GrantConfig},
    };
    use shokaku_core::proto::{Sc12010, Sc12201};
    let dir = std::env::temp_dir().join(format!("projection-grant-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for (name, value) in [
        ("gameset", "{}"),
        ("item_data_statistics", "{}"),
        (
            "ship_data_statistics",
            r#"{"10":{"name":"A","nationality":1}}"#,
        ),
        (
            "ship_data_template",
            r#"{"10":{"group_type":1,"star":1,"energy":150}}"#,
        ),
        ("ship_data_group", r#"{"1":{"group_type":1}}"#),
        ("skill_data_template", "{}"),
        (
            "ship_skin_template",
            r#"{"21":{"name":"skin","ship_group":1,"skin_type":0}}"#,
        ),
        ("ship_level", r#"{"125":{"level":125}}"#),
        ("intimacy_template", r#"{"7":{"upper_bound":20000}}"#),
    ] {
        std::fs::write(dir.join(format!("{name}.json")), value).unwrap();
    }
    let data = GameData::load(&dir).unwrap();
    let config = GrantConfig {
        retrofit: ship_grant::Retrofit::None,
        strength: ship_grant::Retrofit::None,
        ..GrantConfig::default()
    };
    let mut grant = ship_grant::build(&data, &config).unwrap();
    let base = grant.ships[0].clone();
    grant.ships = (1..=251)
        .map(|id| {
            let mut s = base.clone();
            s.id = id;
            s
        })
        .collect();
    let frames: Vec<_> = [11000, 11002, 11003, 12001, 15001, 12010, 12201, 17001]
        .into_iter()
        .map(|packet_id| Frame {
            marker: 0,
            packet_id,
            packet_index: 0,
            payload: vec![],
        })
        .collect();
    let snapshot = Snapshot {
        region: Region::Jp,
        id: 1,
        frames,
        owned_ship_ids: BTreeSet::new(),
        ship_rename_info: Default::default(),
    };
    let mut doc = PlayerDocument::default();
    doc.ship_locks.insert(1, true);
    doc.ship_names.insert(
        1,
        ShipProgress {
            name: "name".into(),
            rename_time: 123,
        },
    );
    doc.ship_preferences.insert(1, 2);
    doc.ship_skins.insert(
        1,
        ShipSkin {
            skin_id: 21,
            skin_shadow: 0,
        },
    );
    let request = Frame {
        marker: 0,
        packet_id: 11001,
        packet_index: 7,
        payload: vec![8, 1],
    };
    let bytes = project_with_grant(&snapshot, 1, &request, &doc, 0, Some(&grant)).unwrap();
    let mut input = bytes.as_slice();
    let mut result = Vec::new();
    while let Some(frame) = crate::protocol::read_frame(&mut input).unwrap() {
        assert_eq!(frame.packet_index, 7);
        result.push(frame);
    }
    assert_eq!(
        result.iter().map(|f| f.packet_id).collect::<Vec<_>>(),
        vec![11000, 11002, 11003, 12001, 12010, 15001, 12201, 17001]
    );
    assert_eq!(
        WireMessage::parse(&result[1].payload)
            .unwrap()
            .last_varint(3),
        Some(251)
    );
    let player = WireMessage::parse(&result[2].payload).unwrap();
    assert_eq!(player.last_varint(23), Some(251));
    assert_eq!(player.last_varint(10), Some(u64::from(grant.dock_capacity)));
    let first = Sc12001::decode(result[3].payload.as_slice()).unwrap();
    assert_eq!(first.shiplist.len(), 101);
    let ship = &first.shiplist[0];
    assert_eq!(
        (
            ship.is_locked,
            ship.name.as_deref(),
            ship.change_name_timestamp,
            ship.common_flag,
            ship.skin_id
        ),
        (1, Some("name"), Some(123), Some(2), 21)
    );
    assert_eq!(
        Sc12010::decode(result[4].payload.as_slice())
            .unwrap()
            .ship_list
            .len(),
        150
    );
    assert!(result[3..=4].iter().all(|f| f.payload.len() <= 65530));
    let skins = Sc12201::decode(result[6].payload.as_slice()).unwrap();
    assert_eq!(
        skins
            .skin_list
            .iter()
            .map(|s| (s.id, s.time))
            .collect::<Vec<_>>(),
        vec![(21, 0)]
    );
    std::fs::remove_dir_all(dir).unwrap();
}

mod wire;
