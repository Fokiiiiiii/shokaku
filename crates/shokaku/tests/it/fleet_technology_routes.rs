use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs64001, Cs64003, Cs64005, Cs64007, Sc64002, Sc64004, Sc64006, Sc64008},
    protocol::read_frame,
};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

fn state_file(
    profile: shokaku::player::commander_lookup::AuthenticatedProfile,
    extra: serde_json::Value,
) -> std::path::PathBuf {
    let path = crate::support::temp_dir().join(format!(
        "shokaku-fleet-technology-{}-{}.json",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let mut value = serde_json::json!({
        "region": "JP",
        "account_id": 190001,
        "commander_id": profile.commander_id,
        "exercise": {
            "score": 0, "rank": 0, "fight_count": 5, "fight_count_reset_time": 0,
            "flash_target_count": 3, "vanguard_ship_id_list": [], "main_ship_id_list": [], "target_list": []
        },
        "guild_membership": "not_joined"
    });
    value
        .as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    std::fs::write(&path, value.to_string()).unwrap();
    path
}

#[test]
fn fleet_technology_accepts_value_above_one_hundred_from_jp_table() {
    use shokaku::proto::{Cs64009, Sc64010, Techset};
    let Some(path) = common::rewrite_fixture(100, 0, false) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let state = state_file(
        snapshot.authenticated_profile(190001).unwrap(),
        serde_json::json!({}),
    );
    let data = common::gamedata_dir();
    let rows = (1..=210)
        .map(|id| {
            (
                id.to_string(),
                serde_json::json!({
                    "add_get_shiptype": [1], "add_get_attr": 1, "add_get_value": 1
                }),
            )
        })
        .collect::<serde_json::Map<_, _>>();
    std::fs::write(
        data.join("fleet_tech_ship_template.json"),
        serde_json::to_vec(&rows).unwrap(),
    )
    .unwrap();
    let native = std::env::var_os("SHOKAKU_TEST_GAMEDATA").map(std::path::PathBuf::from);
    let (server, _, mut auth) =
        common::launch(&path, &state, Some(native.as_deref().unwrap_or(&data)));
    common::login(&mut auth);
    for (value, result) in [(101, 0), (u32::MAX, 1)] {
        common::send(
            &mut auth,
            64009,
            7,
            &Cs64009 {
                techset_list: vec![Techset {
                    ship_type: 1,
                    attr_type: 1,
                    set_value: value,
                }],
            }
            .encode_to_vec(),
        );
        let response =
            Sc64010::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
        assert_eq!(response.result, result);
    }
    let stored: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state).unwrap()).unwrap();
    assert_eq!(
        stored["fleet_technology_attr_additions"][0]["set_value"],
        101
    );
    drop((server, auth));
    std::fs::remove_file(state).unwrap();
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}
#[test]
fn research_start_spends_gold_and_projects_study_state() {
    let Some(path) = common::rewrite_fixture_custom(100, 0, false, |player| {
        if let Some(gold) = player
            .resource_list
            .iter_mut()
            .find(|resource| resource.r#type == 1)
        {
            gold.num = 100_000;
        } else {
            player.resource_list.push(shokaku::proto::Resource {
                r#type: 1,
                num: 100_000,
            });
        }
    }) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let state_path = state_file(profile, serde_json::json!({}));
    let (server, unauth, mut auth) = common::launch(&path, &state_path, None);
    drop(unauth);
    common::login(&mut auth);

    common::send(
        &mut auth,
        64001,
        3,
        &Cs64001 {
            tech_group_id: 1,
            tech_id: 1001,
        }
        .encode_to_vec(),
    );
    let started =
        Sc64002::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(started.result, 0);
    let saved: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(
        saved["fleet_technology"]["groups"]["1"]["study_tech_id"],
        1001
    );
    assert!(
        saved["fleet_technology"]["groups"]["1"]["study_finish_time"]
            .as_u64()
            .unwrap()
            > 0
    );
    assert_eq!(saved["inventory"]["deltas"][0]["amount"], -1000);
    drop((server, auth));
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_file(path).unwrap();
}

#[test]
fn completed_research_and_claims_round_trip_for_both_award_packets() {
    let Some(path) = common::rewrite_fixture(100, 0, false) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let state_path = state_file(
        profile,
        serde_json::json!({
            "fleet_technology": {"groups": {
                "1": {"effect_tech_id": 0, "study_tech_id": 1001, "study_finish_time": 1, "rewarded_tech": 0},
                "2": {"effect_tech_id": 2003, "study_tech_id": 0, "study_finish_time": 0, "rewarded_tech": 2001}
            }}
        }),
    );
    let (server, unauth, mut auth) = common::launch(&path, &state_path, None);
    drop(unauth);
    common::login(&mut auth);

    common::send(
        &mut auth,
        64003,
        4,
        &Cs64003 { tech_group_id: 1 }.encode_to_vec(),
    );
    let finished =
        Sc64004::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(finished.result, 0);

    common::send(
        &mut auth,
        64005,
        5,
        &Cs64005 {
            group_id: 1,
            tech_id: 1001,
        }
        .encode_to_vec(),
    );
    let awarded =
        Sc64006::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(awarded.result, 0);
    assert_eq!(awarded.rewards.len(), 3);

    common::send(&mut auth, 64007, 6, &Cs64007 { r#type: 1 }.encode_to_vec());
    let awarded_all =
        Sc64008::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(awarded_all.result, 0);
    assert_eq!(awarded_all.rewards.len(), 6);

    drop((server, auth));
    let saved: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(
        saved["fleet_technology"]["groups"]["1"]["effect_tech_id"],
        1001
    );
    assert_eq!(
        saved["fleet_technology"]["groups"]["1"]["rewarded_tech"],
        1001
    );
    assert_eq!(
        saved["fleet_technology"]["groups"]["2"]["rewarded_tech"],
        2003
    );
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_file(path).unwrap();
}
