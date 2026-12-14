use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};
use std::{collections::BTreeSet, fs, path::Path};

fn sync(stream: &mut std::net::TcpStream) -> Vec<shokaku::protocol::Frame> {
    common::send(stream, 11001, 7, &[8, 1]);
    let mut frames = Vec::new();
    loop {
        let frame = read_frame(stream).unwrap().unwrap();
        let done = frame.packet_id == 11002;
        frames.push(frame);
        if done {
            return frames;
        }
    }
}

fn ids(frames: &[shokaku::protocol::Frame]) -> Vec<u32> {
    frames
        .iter()
        .flat_map(|frame| match frame.packet_id {
            12001 => Sc12001::decode(frame.payload.as_slice())
                .unwrap()
                .shiplist
                .into_iter()
                .map(|s| s.id)
                .collect::<Vec<_>>(),
            12010 => Sc12010::decode(frame.payload.as_slice())
                .unwrap()
                .ship_list
                .into_iter()
                .map(|s| s.id)
                .collect(),
            _ => Vec::new(),
        })
        .collect()
}

fn transact(
    stream: &mut std::net::TcpStream,
    packet: u16,
    payload: Vec<u8>,
) -> shokaku::protocol::Frame {
    common::send(stream, packet, 42, &payload);
    let frame = read_frame(stream).unwrap().unwrap();
    assert_eq!(frame.packet_id, packet + 1);
    frame
}

fn read_doc(path: &Path) -> serde_json::Value {
    serde_json::from_slice(&crate::support::state::read(path).unwrap()).unwrap()
}

#[test]
fn grant_end_to_end_persists_and_extends_granted_roster() {
    let Some(snapshot_path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let snapshot_path = std::path::PathBuf::from(snapshot_path);
    let snapshot = Snapshot::load(&snapshot_path, Region::Jp, 190001).unwrap();
    let (dir, config) = common::grant_fixture(&[12001, 12010]);
    let state = dir.join("player-state.json");
    let profile = snapshot.authenticated_profile(190001).unwrap();
    crate::support::state::write(&state, serde_json::json!({
        "region":"JP", "account_id":190001, "commander_id":profile.commander_id,
        "exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},
        "guild_membership":"not_joined"
    }).to_string()).unwrap();
    let expected = vec![1_212_001, 1_212_010];
    let snapshot_ids = snapshot.owned_ship_ids().clone();
    let (server, _, mut stream) =
        common::launch_with_grant(&snapshot_path, &state, Some(&dir), Some(&config));
    common::login(&mut stream);
    let initial = sync(&mut stream);
    assert_eq!(ids(&initial), expected);
    assert!(snapshot_ids.is_disjoint(&ids(&initial).into_iter().collect()));
    let first = Sc12001::decode(
        initial
            .iter()
            .find(|f| f.packet_id == 12001)
            .unwrap()
            .payload
            .as_slice(),
    )
    .unwrap();
    assert_eq!(
        first
            .shiplist
            .iter()
            .filter(|s| s.id == expected[0])
            .count(),
        1
    );
    assert_eq!(first.shiplist[0].id, expected[0]);
    let ships = initial
        .iter()
        .find(|f| f.packet_id == 12010)
        .map(|f| Sc12010::decode(f.payload.as_slice()).unwrap().ship_list)
        .unwrap();
    assert_eq!(
        ships.iter().map(|s| s.id).collect::<Vec<_>>(),
        vec![expected[1]]
    );
    let commander = Sc11003::decode(
        initial
            .iter()
            .find(|f| f.packet_id == 11003)
            .unwrap()
            .payload
            .as_slice(),
    )
    .unwrap();
    assert_eq!(commander.ship_count, 2);
    assert_eq!(commander.ship_bag_max, 4000);
    let skin_frame = initial.iter().find(|f| f.packet_id == 12201).unwrap();
    assert_eq!(
        Sc12201::decode(skin_frame.payload.as_slice())
            .unwrap()
            .skin_list
            .iter()
            .map(|s| s.id)
            .collect::<Vec<_>>(),
        vec![12201, 12202]
    );

    let chosen = expected[0];
    assert_eq!(
        Sc12023::decode(
            transact(
                &mut stream,
                12022,
                Cs12022 {
                    ship_id_list: vec![chosen],
                    is_locked: 1
                }
                .encode_to_vec()
            )
            .payload
            .as_slice()
        )
        .unwrap()
        .result,
        0
    );
    assert_eq!(
        Sc12041::decode(
            transact(
                &mut stream,
                12040,
                Cs12040 {
                    ship_id: chosen,
                    flag: 1
                }
                .encode_to_vec()
            )
            .payload
            .as_slice()
        )
        .unwrap()
        .result,
        0
    );
    assert_eq!(
        Sc12035::decode(
            transact(
                &mut stream,
                12034,
                Cs12034 {
                    ship_id: chosen,
                    name: "Renamed".into()
                }
                .encode_to_vec()
            )
            .payload
            .as_slice()
        )
        .unwrap()
        .result,
        0
    );
    assert_eq!(
        Sc12035::decode(
            transact(
                &mut stream,
                12034,
                Cs12034 {
                    ship_id: chosen,
                    name: "Again".into()
                }
                .encode_to_vec()
            )
            .payload
            .as_slice()
        )
        .unwrap()
        .result,
        4
    );
    assert_eq!(
        Sc12203::decode(
            transact(
                &mut stream,
                12202,
                Cs12202 {
                    ship_id: chosen,
                    skin_id: 12201,
                    skin_shadow: 0
                }
                .encode_to_vec()
            )
            .payload
            .as_slice()
        )
        .unwrap()
        .result,
        0
    );
    assert_eq!(
        Sc12203::decode(
            transact(
                &mut stream,
                12202,
                Cs12202 {
                    ship_id: chosen,
                    skin_id: 12203,
                    skin_shadow: 0
                }
                .encode_to_vec()
            )
            .payload
            .as_slice()
        )
        .unwrap()
        .result,
        1
    );
    assert_eq!(
        Sc11801::decode(
            transact(&mut stream, 11800, Cs11800 { r#type: 0 }.encode_to_vec())
                .payload
                .as_slice()
        )
        .unwrap()
        .ship_count,
        2
    );
    let count_reply = transact(
        &mut stream,
        12212,
        Cs12212 {
            ship_id_list: expected.clone(),
        }
        .encode_to_vec(),
    );
    Sc12213::decode(count_reply.payload.as_slice()).unwrap();
    assert_eq!(
        Sc12209::decode(
            transact(
                &mut stream,
                12208,
                Cs12208 {
                    ship_shadow_list: vec![Kvdata2 {
                        key: chosen,
                        value1: 0,
                        value2: 1
                    }]
                }
                .encode_to_vec()
            )
            .payload
            .as_slice()
        )
        .unwrap()
        .result,
        0
    );
    assert_eq!(
        Sc12209::decode(
            transact(
                &mut stream,
                12208,
                Cs12208 {
                    ship_shadow_list: vec![Kvdata2 {
                        key: u32::MAX,
                        value1: 0,
                        value2: 1
                    }]
                }
                .encode_to_vec()
            )
            .payload
            .as_slice()
        )
        .unwrap()
        .result,
        1
    );
    assert_eq!(
        Sc17108::decode(
            transact(
                &mut stream,
                17107,
                Cs17107 {
                    ship_group_id: chosen - 1_200_000
                }
                .encode_to_vec()
            )
            .payload
            .as_slice()
        )
        .unwrap()
        .result,
        0
    );
    assert_eq!(read_frame(&mut stream).unwrap().unwrap().packet_id, 17004);
    let saved = read_doc(&state);
    let body: Vec<u8> =
        serde_json::from_value(saved["ship_rows"][chosen.to_string()]["body"].clone()).unwrap();
    let row = shokaku::wire::WireMessage::parse(&body).unwrap();
    assert_eq!(row.last_varint(8), Some(1));
    assert_eq!(row.length_delimited(17), Some(&b"Renamed"[..]));
    assert_eq!(row.last_varint(15), Some(12201));
    assert_eq!(row.last_varint(20), Some(1));
    drop(stream);
    drop(server);

    let (server, _, mut stream) = common::launch_from_redb(&state, Some(&dir), Some(&config));
    common::login(&mut stream);
    let restarted = sync(&mut stream);
    assert_eq!(ids(&restarted), expected);
    let ship = Sc12001::decode(
        restarted
            .iter()
            .find(|f| f.packet_id == 12001)
            .unwrap()
            .payload
            .as_slice(),
    )
    .unwrap()
    .shiplist
    .into_iter()
    .find(|s| s.id == chosen)
    .unwrap();
    assert_eq!(
        (ship.is_locked, ship.name.as_deref(), ship.skin_id),
        (1, Some("Renamed"), 12201)
    );
    drop(stream);
    drop(server);

    let expanded = dir.join("grant-expanded.json");
    let mut stats: serde_json::Value =
        serde_json::from_slice(&fs::read(dir.join("ship_data_statistics.json")).unwrap()).unwrap();
    stats["12020"] = serde_json::json!({"name":"Grant 12020","nationality":1});
    fs::write(dir.join("ship_data_statistics.json"), stats.to_string()).unwrap();
    let mut templates: serde_json::Value =
        serde_json::from_slice(&fs::read(dir.join("ship_data_template.json")).unwrap()).unwrap();
    templates["12020"] =
        serde_json::json!({"group_type":12020,"star":1,"strengthen_id":1,"energy":150});
    fs::write(dir.join("ship_data_template.json"), templates.to_string()).unwrap();
    let mut groups: serde_json::Value =
        serde_json::from_slice(&fs::read(dir.join("ship_data_group.json")).unwrap()).unwrap();
    groups["12020"] = serde_json::json!({"group_type":12020});
    fs::write(dir.join("ship_data_group.json"), groups.to_string()).unwrap();
    let mut skins: serde_json::Value =
        serde_json::from_slice(&fs::read(dir.join("ship_skin_template.json")).unwrap()).unwrap();
    skins["12203"] =
        serde_json::json!({"name":"Grant skin 12020","ship_group":12020,"skin_type":0});
    fs::write(dir.join("ship_skin_template.json"), skins.to_string()).unwrap();
    fs::write(&expanded, serde_json::json!({"ships":{"mode":"groups","groups":[12001,12010,12020]},"id_offset":1200000}).to_string()).unwrap();
    let (server, _, mut stream) =
        common::launch_with_grant(&snapshot_path, &state, Some(&dir), Some(&expanded));
    common::login(&mut stream);
    let final_frames = sync(&mut stream);
    let final_ids = ids(&final_frames);
    assert_eq!(final_ids, vec![1_212_001, 1_212_010, 1_212_020]);
    let preserved = Sc12001::decode(
        final_frames
            .iter()
            .find(|f| f.packet_id == 12001)
            .unwrap()
            .payload
            .as_slice(),
    )
    .unwrap()
    .shiplist
    .into_iter()
    .find(|s| s.id == chosen)
    .unwrap();
    assert_eq!(
        (
            preserved.is_locked,
            preserved.name.as_deref(),
            preserved.skin_id
        ),
        (1, Some("Renamed"), 12201)
    );
    drop(stream);
    drop(server);
    fs::remove_file(state).unwrap();
    fs::remove_dir_all(dir).unwrap();
}

#[test]
#[ignore]
fn grant_real_gamedata_full_login_sync_metrics() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let gamedata =
        std::env::var_os("SHOKAKU_TEST_GAMEDATA").expect("SHOKAKU_TEST_GAMEDATA required");
    let snapshot_path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&snapshot_path, Region::Jp, 190001).unwrap();
    let dir = std::path::PathBuf::from(gamedata);
    let grant =
        crate::support::temp_dir().join(format!("grant-all-groups-{}.json", std::process::id()));
    fs::write(
        &grant,
        r#"{"ships":{"mode":"all_groups"},"skins":{"mode":"all"}}"#,
    )
    .unwrap();
    let start = std::time::Instant::now();
    let (server, state, _, _unused_stream) = common::start(&snapshot_path, &snapshot);
    drop(server);
    let boot = std::time::Instant::now();
    let (server, _, mut stream) =
        common::launch_with_grant(&snapshot_path, &state, Some(&dir), Some(&grant));
    let startup_ms = boot.elapsed().as_millis();
    common::login(&mut stream);
    let sync_start = std::time::Instant::now();
    let frames = sync(&mut stream);
    let sync_ms = sync_start.elapsed().as_millis();
    let ship_frames: Vec<_> = frames
        .iter()
        .filter(|f| matches!(f.packet_id, 12001 | 12010))
        .collect();
    let count = ids(&frames).len();
    let first_count = Sc12001::decode(
        ship_frames
            .iter()
            .find(|f| f.packet_id == 12001)
            .unwrap()
            .payload
            .as_slice(),
    )
    .unwrap()
    .shiplist
    .len();
    let rest_count: usize = ship_frames
        .iter()
        .filter(|f| f.packet_id == 12010)
        .map(|f| {
            Sc12010::decode(f.payload.as_slice())
                .unwrap()
                .ship_list
                .len()
        })
        .sum();
    let skin_count: usize = frames
        .iter()
        .filter(|f| f.packet_id == 12201)
        .map(|f| {
            Sc12201::decode(f.payload.as_slice())
                .unwrap()
                .skin_list
                .len()
        })
        .sum();
    let max_body = frames.iter().map(|f| f.payload.len()).max().unwrap_or(0);
    let total_bytes: usize = frames
        .iter()
        .map(|f| {
            shokaku::protocol::encode_frame(f.packet_id, f.packet_index, &f.payload)
                .unwrap()
                .len()
        })
        .sum();
    let sc11003 = Sc11003::decode(
        frames
            .iter()
            .find(|f| f.packet_id == 11003)
            .unwrap()
            .payload
            .as_slice(),
    )
    .unwrap();
    let sc11002 = frames.iter().find(|f| f.packet_id == 11002).unwrap();
    let ship_count_11002 = shokaku::wire::WireMessage::parse(&sc11002.payload)
        .unwrap()
        .last_varint(3)
        .unwrap();
    let all_ids: BTreeSet<_> = ids(&frames).into_iter().collect();
    eprintln!(
        "real grant metrics: startup_ms={startup_ms} ships={count} 12001={first_count} 12010={rest_count} frames={} max_body_bytes={max_body} skins={skin_count} Sc11003_ship_count={} Sc11003_dock={} Sc11002_ship_count={} login_bytes={} sync_ms={sync_ms} elapsed_ms={}",
        frames.len(),
        sc11003.ship_count,
        sc11003.ship_bag_max,
        ship_count_11002,
        total_bytes,
        start.elapsed().as_millis()
    );
    let data = shokaku::player::gamedata::GameData::load(&dir).unwrap();
    let expected_ships = data
        .ship_groups()
        .iter()
        .filter_map(|group| group.group_type)
        .collect::<BTreeSet<_>>()
        .len();
    let expected_skins = data
        .skins()
        .iter()
        .filter(|skin| {
            matches!(skin.skin_type, Some(0 | 1 | 4 | 5))
                && data.ship_group(skin.ship_group).is_some()
        })
        .count();
    assert_eq!(count, expected_ships);
    assert_eq!(first_count, 101);
    assert_eq!(first_count + rest_count, expected_ships);
    assert_eq!(skin_count, expected_skins);
    assert_eq!(sc11003.ship_count as usize, expected_ships);
    assert_eq!(ship_count_11002 as usize, expected_ships);
    assert_eq!(all_ids.len(), expected_ships);
    drop(stream);
    drop(server);
    fs::remove_file(state).unwrap();
    let _ = fs::remove_file(grant);
}

#[test]
fn granted_ship_group_like_sends_push() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (dir, config) = common::grant_fixture(&[12001]);
    let state = dir.join("player-state.json");
    let profile = snapshot.authenticated_profile(190001).unwrap();
    crate::support::state::write(&state, serde_json::json!({
        "region":"JP", "account_id":190001, "commander_id":profile.commander_id,
        "exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},
        "guild_membership":"not_joined"
    }).to_string()).unwrap();
    let (_server, _, mut stream) =
        common::launch_with_grant(Path::new(&path), &state, Some(&dir), Some(&config));
    common::login(&mut stream);
    let response = transact(
        &mut stream,
        17107,
        Cs17107 {
            ship_group_id: 12001,
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc17108::decode(response.payload.as_slice()).unwrap().result,
        0
    );
    let push = read_frame(&mut stream).unwrap().unwrap();
    assert_eq!((push.packet_id, push.packet_index), (17004, 0));
    let info = Sc17004::decode(push.payload.as_slice()).unwrap().ship_info;
    assert_eq!((info.id, info.heart_flag), (12001, 1));
}
