use prost::Message;
use shokaku::{
    backyard::{dorm_state, layout, ship_experience},
    fleet::naval_academy::AcademyState,
    login::{
        Region,
        new_account::{NewAccount, generate_created_without_data},
        projection,
    },
    network::router::{Commander, Ctx, FixedClock},
    player::{
        document::{Membership, PlayerDocument},
        gamedata::GameData,
        state::PlayerState,
    },
    proto::{Cs19002, Cs19004, Cs19026, Sc12001, Sc19001},
    protocol::{Frame, read_frame},
};
use std::fs;

#[test]
fn settlement_and_exit_persist_exp_and_food_across_reload() {
    check_settlement(900, 30, 1, None);
}

#[test]
fn dorm_settlement_uses_gamedata_interval_exp_cap_and_food_cost() {
    let data = crate::common::gamedata_dir();
    fs::write(
        data.join("dorm_data_template.json"),
        r#"{"1":{"time":300,"exp":0,"consume":2}}"#,
    )
    .unwrap();
    fs::write(data.join("ship_level.json"), r#"{"1":{"exp":10000}}"#).unwrap();
    let mut gameset = serde_json::json!({
        "dorm_exp_base": {"key_value": 20},
        "dorm_exp_ratio_comfort_degree": {"key_value": 1},
        "dorm_exp_once_limit_base": {"key_value": 15},
        "dorm_exp_once_limit_by_level": {"key_value": 0}
    });
    for i in 1..=6 {
        for kind in ["exp", "food"] {
            gameset[format!("dorm_{kind}_ratio_by_{i}")] = serde_json::json!({"key_value": 100});
        }
    }
    fs::write(
        data.join("gameset.json"),
        serde_json::to_vec(&gameset).unwrap(),
    )
    .unwrap();
    check_settlement(300, 15, 2, Some(&GameData::load(data).unwrap()));
}

fn check_settlement(period: u32, exp: u32, food_cost: u32, gamedata: Option<&GameData>) {
    let account_id = 190001;
    let start = 1_700_000_000;
    let snapshot = generate_created_without_data(
        NewAccount {
            name: "Dorm Test".into(),
            ship_id: 101171,
            account_id,
            now: start,
        },
        Region::Jp,
    )
    .unwrap();
    let profile = snapshot.authenticated_profile(account_id).unwrap();
    let path =
        crate::support::temp_dir().join(format!("shokaku-dorm-exp-{}.json", std::process::id()));
    fs::write(
        &path,
        serde_json::to_vec(&PlayerDocument {
            region: "JP".into(),
            account_id,
            commander_id: profile.commander_id,
            guild_membership: Membership::NotJoined,
            ..Default::default()
        })
        .unwrap(),
    )
    .unwrap();
    let load = || PlayerState::load(&path, Region::Jp, profile, snapshot.owned_ship_ids()).unwrap();
    let state = load();
    let commander = Commander(account_id);
    let initial = Sc12001::decode(snapshot.payload(12001).unwrap())
        .unwrap()
        .shiplist
        .remove(0);
    let mut dorm = Sc19001::decode(snapshot.payload(19001).unwrap()).unwrap();
    dorm.lv = 1;
    dorm.food = 1 + 2 * food_cost;
    let mut trained = initial.clone();
    trained.exp += 40;
    state
        .write(Some(account_id), |doc| {
            let mut academy = AcademyState::default();
            academy
                .ship_updates
                .insert(trained.id, trained.encode_to_vec());
            doc.academy = Some(academy);
            doc.backyard = Some(dorm_state::BackyardState {
                snapshot: dorm.encode_to_vec(),
                ..Default::default()
            });
            Ok::<_, ()>(())
        })
        .unwrap()
        .ok()
        .unwrap();
    let ctx = Ctx {
        player_state: Some(&state),
        grant: None,
        snapshot: Some(&snapshot),
        gamedata,
        clock: &FixedClock(start),
    };
    assert_eq!(
        dorm_state::add_ship(
            &ctx,
            commander,
            Cs19002 {
                ship_id: initial.id,
                r#type: 1,
            },
        )
        .unwrap()
        .result,
        0
    );

    let ctx = Ctx {
        clock: &FixedClock(start + period),
        ..ctx
    };
    assert_eq!(
        state.read(Some(account_id), |doc| {
            doc.backyard_pop.as_ref().unwrap().last_tick[&initial.id]
        }),
        Some(start)
    );
    assert_eq!(
        state.read(Some(account_id), |doc| {
            Sc19001::decode(doc.backyard.as_ref().unwrap().snapshot.as_slice())
                .unwrap()
                .next_timestamp
        }),
        Some(start + period)
    );
    let first = ship_experience::ship_exp(&ctx, commander, Cs19026 { r#type: 0 }).unwrap();
    assert_eq!(
        (first.exp, first.food, first.next_timestamp),
        (exp, food_cost, start + 2 * period)
    );
    let repeated = ship_experience::ship_exp(&ctx, commander, Cs19026 { r#type: 0 }).unwrap();
    assert_eq!((repeated.exp, repeated.food), (0, 0));
    let ctx = Ctx {
        clock: &FixedClock(start + 2 * period),
        ..ctx
    };
    let request = Cs19004 {
        ship_id: initial.id,
    };
    let exit = layout::remove_ship(&ctx, commander, request.clone()).unwrap();
    assert_eq!((exit.response.result, exit.response.exp), (0, exp));
    assert_eq!(exit.pushes.len(), 1);
    assert_eq!(exit.pushes[0].packet_id, 19001);
    let updated = Sc19001::decode(exit.pushes[0].payload.as_slice()).unwrap();
    assert_eq!(updated.food, 1);
    assert!(updated.ship_list.is_empty());
    assert_eq!(
        layout::remove_ship(&ctx, commander, request)
            .unwrap()
            .response
            .result,
        1
    );

    drop(state);
    let reloaded = load();
    let request = Frame {
        marker: 0,
        packet_id: 11001,
        packet_index: 1,
        payload: vec![8, 0],
    };
    let projected = reloaded
        .read(Some(account_id), |doc| {
            projection::project(&snapshot, account_id, &request, doc, start + 2 * period)
        })
        .flatten()
        .unwrap();
    let mut frames = projected.as_slice();
    let mut ship_exp = None;
    let mut saved_dorm = None;
    while let Some(frame) = read_frame(&mut frames).unwrap() {
        match frame.packet_id {
            12001 => {
                let ships = Sc12001::decode(frame.payload.as_slice()).unwrap();
                ship_exp = ships
                    .shiplist
                    .iter()
                    .find(|s| s.id == initial.id)
                    .map(|s| s.exp);
            }
            19001 => saved_dorm = Some(Sc19001::decode(frame.payload.as_slice()).unwrap()),
            _ => {}
        }
    }
    assert_eq!(ship_exp, Some(trained.exp + 2 * exp));
    let saved_dorm = saved_dorm.unwrap();
    assert_eq!(saved_dorm.food, 1);
    assert!(saved_dorm.ship_list.is_empty());
    drop(reloaded);
    fs::remove_file(&path).unwrap();
    fs::remove_file(path.with_extension("redb.lock")).unwrap();
}

#[test]
fn dorm_pop_first_poll_uses_login_time_and_harvest_caps_affection() {
    use shokaku::{
        backyard::{harvest, pop},
        inventory::ledger::{DropKind, Inventory},
        proto::{Cs19009, Cs19011, Cs19013, ShipinfoInDorm},
    };
    let account = 190001;
    let start = 1_700_000_000;
    let snapshot = generate_created_without_data(
        NewAccount {
            name: "Dorm Pop".into(),
            ship_id: 101171,
            account_id: account,
            now: start,
        },
        Region::Jp,
    )
    .unwrap();
    let profile = snapshot.authenticated_profile(account).unwrap();
    let path = crate::support::temp_dir().join("dorm-pop.json");
    let ship = *snapshot.owned_ship_ids().iter().next().unwrap();
    let mut dorm = Sc19001::decode(snapshot.payload(19001).unwrap()).unwrap();
    dorm.ship_list = vec![ShipinfoInDorm {
        id: ship,
        floor: 1,
        tid: 101171,
        ..Default::default()
    }];
    let document = PlayerDocument {
        region: "JP".into(),
        account_id: account,
        commander_id: profile.commander_id,
        guild_membership: Membership::NotJoined,
        backyard: Some(dorm_state::BackyardState {
            snapshot: dorm.encode_to_vec(),
            ship_intimacy: [(ship, 9_999)].into(),
        }),
        ..Default::default()
    };
    fs::write(&path, serde_json::to_vec(&document).unwrap()).unwrap();
    let load = || PlayerState::load(&path, Region::Jp, profile, snapshot.owned_ship_ids()).unwrap();
    let before = FixedClock(start);
    let after = FixedClock(start + 1800);
    let state = load();
    let context = |clock| Ctx {
        snapshot: Some(&snapshot),
        player_state: Some(&state),
        grant: None,
        gamedata: None,
        clock,
    };
    let commander = Commander(account);
    pop::seed_for_login(&context(&before), account).unwrap();
    pop::route(&context(&after), commander, Cs19009 { r#type: 0 }).unwrap();
    assert_eq!(
        state.read(Some(account), |doc| doc
            .backyard_pop
            .as_ref()
            .unwrap()
            .last_tick[&ship]),
        Some(start + 1800)
    );

    let inventory = Inventory::import_packets(
        snapshot.payload(11003).unwrap(),
        snapshot.payload(15001).unwrap(),
    )
    .unwrap();
    for (index, (amount, proposed, expected)) in [
        (3, false, 10_000),
        (2, false, 10_000),
        (2, false, 10_000),
        (4, true, 10_004),
    ]
    .into_iter()
    .enumerate()
    {
        dorm.ship_list[0].pop_intimacy = amount;
        dorm.ship_list[0].pop_icon = 2;
        state
            .write(Some(account), |doc| {
                let backyard = doc.backyard.as_mut().unwrap();
                backyard.snapshot = dorm.encode_to_vec();
                if index == 1 {
                    backyard.ship_intimacy.insert(ship, 10_001);
                }
                if proposed {
                    doc.ship_oaths.insert(ship, start);
                }
                Ok::<_, ()>(())
            })
            .unwrap()
            .ok()
            .unwrap();
        let result = match index {
            0 => {
                harvest::harvest_intimacy(&context(&after), commander, Cs19011 { id: ship })
                    .unwrap()
                    .result
            }
            1 => {
                harvest::harvest_intimacy(&context(&after), commander, Cs19011 { id: 0 })
                    .unwrap()
                    .result
            }
            _ => {
                harvest::harvest_money(&context(&after), commander, Cs19013 { id: ship })
                    .unwrap()
                    .result
            }
        };
        assert_eq!(result, 0);
        let document: PlayerDocument =
            serde_json::from_slice(&crate::support::state::read(&path).unwrap()).unwrap();
        assert_eq!(document.saved_intimacy(ship).unwrap(), expected);
        assert_eq!(
            inventory
                .effective(&document.inventory.unwrap())
                .balance(DropKind::Resource, 6),
            inventory.balance(DropKind::Resource, 6) + (index as u64 + 1) * 2
        );
    }
}
