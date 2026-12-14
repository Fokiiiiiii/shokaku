use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{
        Cs50111, Cs50113, Cs61001, Cs61003, Cs61005, Cs61007, Cs61009, Cs61011, Sc11003, Sc50112,
        Sc50114, Sc61002, Sc61004, Sc61006, Sc61008, Sc61010, Sc61012, ShipidPos,
    },
    protocol::read_frame,
};

fn fixture() -> Option<(std::path::PathBuf, Snapshot)> {
    let path = common::rewrite_fixture(100, 0, false)?;
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    Some((path, snapshot))
}

fn launch_authenticated(
    path: &std::path::Path,
    state_path: &std::path::Path,
) -> (crate::support::Server, std::net::TcpStream) {
    let (server, unauth, mut auth) = common::launch(path, state_path, None);
    common::login(&mut auth);
    drop(unauth);
    (server, auth)
}

#[test]
fn inform_and_theme_author_return_client_contract_responses() {
    let Some((path, snapshot)) = fixture() else {
        return;
    };
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let mut saved: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    saved["commander"] =
        serde_json::json!({"name": "Current Author", "renamed_at": 0, "flagship_skin_id": 301051});
    saved["attire"] = serde_json::json!({"icon_frame": 601});
    crate::support::state::write(&state_path, serde_json::to_vec(&saved).unwrap()).unwrap();
    let (server, mut auth) = launch_authenticated(&path, &state_path);

    common::send(
        &mut auth,
        50111,
        11,
        &Cs50111 {
            id: 190002,
            info: "spam".into(),
            content: "reported content".into(),
        }
        .encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(
        Sc50112::decode(response.payload.as_slice()).unwrap().result,
        0
    );
    assert_eq!(response.packet_index, 11);

    let self_id = Sc11003::decode(snapshot.payload(11003).unwrap())
        .unwrap()
        .id;
    common::send(
        &mut auth,
        50113,
        12,
        &Cs50113 { user_id: self_id }.encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    let author = Sc50114::decode(response.payload.as_slice()).unwrap();
    assert_eq!(author.result, 0);
    assert_eq!(author.player.id, self_id);
    assert_eq!(author.player.name, "Current Author");
    let display = author.player.display.unwrap();
    assert_eq!((display.skin, display.icon_frame), (301051, 601));
    drop((server, auth));
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_file(path).unwrap();
}

#[test]
fn guild_operation_and_assault_fleet_persist_valid_changes() {
    let Some((path, snapshot)) = fixture() else {
        return;
    };
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let mut document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    document["guild_membership"] = serde_json::json!("joined");
    let guild = shokaku::proto::Sc60000 {
        guild: shokaku::proto::GuildInfo {
            base: shokaku::proto::GuildBaseInfo {
                id: 42,
                ..Default::default()
            },
            member: vec![shokaku::proto::MemberInfo {
                id: 190001,
                ..Default::default()
            }],
            ..Default::default()
        },
    };
    document["guild_info"] = serde_json::json!(guild.encode_to_vec());
    crate::support::state::write(&state_path, serde_json::to_vec(&document).unwrap()).unwrap();
    let (server, mut auth) = launch_authenticated(&path, &state_path);

    common::send(
        &mut auth,
        61001,
        21,
        &Cs61001 { chapter_id: 1 }.encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(
        Sc61002::decode(response.payload.as_slice()).unwrap().result,
        0
    );

    let ship_id = *snapshot.owned_ship_ids().iter().next().unwrap();
    common::send(
        &mut auth,
        61003,
        22,
        &Cs61003 {
            ship_ids: vec![
                ShipidPos { pos: 1, ship_id },
                ShipidPos { pos: 2, ship_id: 0 },
            ],
        }
        .encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(
        Sc61004::decode(response.payload.as_slice()).unwrap().result,
        0
    );

    drop((server, auth));
    let mut stored: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(stored["guild_requests"]["operations"]["chapter_id"], 1);
    assert_eq!(stored["guild_requests"]["operations"]["capital"], 19_000);
    assert_eq!(
        stored["guild_requests"]["assault_fleet"]["1"]["ship_id"],
        ship_id
    );
    stored["guild_requests"]["assault_fleet"]["1"]["updated_at"] = serde_json::json!(0);
    let old = stored["guild_requests"]["assault_fleet"]["1"]["equipment"][0][0]
        .as_u64()
        .unwrap_or(0);
    let new_equipment = if old == 101 { 102 } else { 101 };
    stored["ship_equipment"] = serde_json::json!({ (ship_id.to_string()): {"1": new_equipment} });
    crate::support::state::write(&state_path, serde_json::to_vec(&stored).unwrap()).unwrap();
    let (server, mut auth) = launch_authenticated(&path, &state_path);
    common::send(&mut auth, 60037, 23, &[8, 0]);
    let guild =
        shokaku::proto::Sc60000::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap();
    assert_eq!(guild.guild.guild_ex.active_event_cnt, 1);
    let edit = Cs61003 {
        ship_ids: vec![ShipidPos { pos: 1, ship_id }],
    };
    common::send(&mut auth, 61003, 24, &edit.encode_to_vec());
    let update =
        Sc61004::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(update.result, 0);
    common::send(&mut auth, 61011, 25, &Cs61011 { r#type: 0 }.encode_to_vec());
    let fleet =
        Sc61012::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(fleet.ships[0].ships[0].equip_info_list[0].id, new_equipment);
    drop((server, auth));
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_file(path).unwrap();
}

#[test]
fn guild_event_and_assault_fleet_reads_return_client_shapes() {
    let Some((path, snapshot)) = fixture() else {
        return;
    };
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let mut document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    document["guild_membership"] = serde_json::json!("joined");
    crate::support::state::write(&state_path, serde_json::to_vec(&document).unwrap()).unwrap();
    let (server, mut auth) = launch_authenticated(&path, &state_path);
    common::send(
        &mut auth,
        61001,
        31,
        &Cs61001 { chapter_id: 1 }.encode_to_vec(),
    );
    read_frame(&mut auth).unwrap().unwrap();

    let ship_id = *snapshot.owned_ship_ids().iter().next().unwrap();
    common::send(
        &mut auth,
        61003,
        36,
        &Cs61003 {
            ship_ids: vec![ShipidPos { pos: 1, ship_id }],
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc61004::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );

    common::send(&mut auth, 61005, 32, &Cs61005 { r#type: 0 }.encode_to_vec());
    let response =
        Sc61006::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(response.result, 0);
    assert_eq!(response.operation.unwrap().base_events[0].event_id, 1_001);

    common::send(
        &mut auth,
        61007,
        33,
        &Cs61007 {
            event_tid: 1_001,
            ship_ids: vec![ship_id],
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc61008::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );

    common::send(&mut auth, 61009, 34, &Cs61009 { r#type: 0 }.encode_to_vec());
    let response =
        Sc61010::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(response.result, 0);
    assert_eq!(response.person_ships.len(), 1);
    assert_eq!(response.person_ships[0].ship.id, ship_id);

    common::send(&mut auth, 61011, 35, &Cs61011 { r#type: 0 }.encode_to_vec());
    let response =
        Sc61012::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(response.result, 0);
    assert_eq!(response.ships[0].ships[0].id, ship_id);

    drop((server, auth));
    let stored: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(stored["guild_requests"]["mission"]["fleets"][0][0], ship_id);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_file(path).unwrap();
}
