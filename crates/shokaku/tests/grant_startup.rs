#[allow(dead_code)]
mod common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Sc12001, Sc12010},
    protocol::read_frame,
};
use std::{fs, process::Command};

fn data() -> std::path::PathBuf {
    let dir = common::gamedata_dir();
    for (name, value) in [
        (
            "ship_data_statistics",
            r#"{"10":{"name":"A","nationality":1}}"#,
        ),
        (
            "ship_data_template",
            r#"{"10":{"group_type":1,"star":1,"strengthen_id":1,"energy":150}}"#,
        ),
        ("ship_data_group", r#"{"1":{"group_type":1}}"#),
        (
            "ship_data_strengthen",
            r#"{"1":{"durability":[0,0,0,0,0],"level_exp":[0,0,0,0,0]}}"#,
        ),
        ("skill_data_template", "{}"),
        (
            "ship_skin_template",
            r#"{"21":{"name":"skin","ship_group":1,"skin_type":0}}"#,
        ),
        ("ship_level", r#"{"125":{"level":125}}"#),
        ("intimacy_template", r#"{"7":{"upper_bound":20000}}"#),
    ] {
        fs::write(dir.join(format!("{name}.json")), value).unwrap();
    }
    dir
}

#[test]
fn grant_startup_errors() {
    let dir = data();
    let config = dir.join("grant.json");
    let run = |with_data: bool| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_shokaku"));
        cmd.arg("127.0.0.1:0")
            .env("SHOKAKU_GRANT", &config)
            .env("SHOKAKU_PLAYER_STATE", dir.join("state"))
            .env("SHOKAKU_LOGIN_SNAPSHOT", dir.join("snapshot"))
            .env_remove("SHOKAKU_GAMEDATA");
        if with_data {
            cmd.env("SHOKAKU_GAMEDATA", &dir);
        }
        cmd.output().unwrap()
    };
    fs::write(&config, "{}").unwrap();
    let output = run(false);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("SHOKAKU_GAMEDATA"));
    for bad in [
        "{",
        r#"{"ships":{"mode":"groups","groups":[999]}}"#,
        r#"{"level":126}"#,
    ] {
        fs::write(&config, bad).unwrap();
        assert!(!run(true).status.success());
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn grant_login_sync_uses_granted_ships() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let dir = data();
    let config = dir.join("grant.json");
    fs::write(&config, r#"{"id_offset":3000000}"#).unwrap();
    let (server, state, _, _) = common::start(&path, &snapshot);
    drop(server);
    let (server, _, mut stream) =
        common::launch_with_grant(&path, &state, Some(&dir), Some(&config));
    common::login(&mut stream);
    common::send(&mut stream, 11001, 7, &[8, 1]);
    let mut ids = Vec::new();
    let bytes = fs::read(&path).unwrap();
    let mut input = bytes.as_slice();
    let mut count = 0;
    while let Some(frame) = read_frame(&mut input).unwrap() {
        if frame.packet_id != 12010 {
            count += 1;
        }
    }
    for _ in 0..count {
        let frame = read_frame(&mut stream).unwrap().unwrap();
        match frame.packet_id {
            12001 => ids.extend(
                Sc12001::decode(frame.payload.as_slice())
                    .unwrap()
                    .shiplist
                    .into_iter()
                    .map(|s| s.id),
            ),
            12010 => ids.extend(
                Sc12010::decode(frame.payload.as_slice())
                    .unwrap()
                    .ship_list
                    .into_iter()
                    .map(|s| s.id),
            ),
            _ => {}
        }
    }
    assert_eq!(ids, vec![3000001]);
    drop(server);
    fs::remove_file(state).unwrap();
    fs::remove_dir_all(dir).unwrap();
}
