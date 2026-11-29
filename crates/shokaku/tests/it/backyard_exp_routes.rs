use prost::Message;
use shokaku::{
    backyard::{extra, layout, ops},
    fleet::naval_academy::AcademyState,
    login::{
        Region,
        new_account::{NewAccount, generate_created_without_data},
        projection,
    },
    network::router::{Commander, Ctx, FixedClock},
    player::{
        document::{Membership, PlayerDocument},
        state::PlayerState,
    },
    proto::{Cs19002, Cs19004, Cs19026, Sc12001, Sc19001},
    protocol::{Frame, read_frame},
};
use std::fs;

#[test]
fn settlement_and_exit_persist_exp_and_food_across_reload() {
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
    dorm.food = 3;
    let mut trained = initial.clone();
    trained.exp += 40;
    state
        .write(Some(account_id), |doc| {
            let mut academy = AcademyState::default();
            academy
                .ship_updates
                .insert(trained.id, trained.encode_to_vec());
            doc.academy = Some(academy);
            doc.backyard = Some(ops::BackyardState {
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
        gamedata: None,
        clock: &FixedClock(start),
    };
    assert_eq!(
        ops::add_ship(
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
        clock: &FixedClock(start + 900),
        ..ctx
    };
    let first = extra::ship_exp(&ctx, commander, Cs19026 { r#type: 0 }).unwrap();
    assert_eq!((first.exp, first.food), (30, 1));
    let repeated = extra::ship_exp(&ctx, commander, Cs19026 { r#type: 0 }).unwrap();
    assert_eq!((repeated.exp, repeated.food), (0, 0));
    let ctx = Ctx {
        clock: &FixedClock(start + 1800),
        ..ctx
    };
    let request = Cs19004 {
        ship_id: initial.id,
    };
    let exit = layout::remove_ship(&ctx, commander, request.clone()).unwrap();
    assert_eq!((exit.response.result, exit.response.exp), (0, 30));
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
            projection::project(&snapshot, account_id, &request, doc, start + 1800)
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
    assert_eq!(ship_exp, Some(trained.exp + 60));
    let saved_dorm = saved_dorm.unwrap();
    assert_eq!(saved_dorm.food, 1);
    assert!(saved_dorm.ship_list.is_empty());
    drop(reloaded);
    fs::remove_file(&path).unwrap();
    fs::remove_file(path.with_extension("json.lock")).unwrap();
}
