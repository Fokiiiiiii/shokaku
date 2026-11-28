#[allow(dead_code)]
mod common;
use prost::Message;
use shokaku::{
    inventory::ledger::{DropKind, Inventory},
    login::{Region, snapshot::Snapshot},
    network::router::{Commander, Ctx, SystemClock},
    player::gamedata::GameData,
    player::state::PlayerState,
    proto::{Cs15002, Cs15006, Cs15008, Cs15010, Cs15012, Iteminfo, Sc15001},
    protocol::encode_frame,
};
use std::fs;

#[test]
fn item_compose_sell_ring_exchange_and_blueprint_exchange_work() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let original = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let fixture =
        std::env::temp_dir().join(format!("shokaku-items-fixture-{}", std::process::id()));
    let mut frames = Vec::new();
    for frame in original.frames() {
        let payload = if frame.packet_id == 15001 {
            let mut bag = Sc15001::decode(frame.payload.as_slice()).unwrap();
            for id in [5001, 5002, 15006, 42000] {
                bag.item_list.retain(|item| item.id != id);
            }
            bag.item_list.extend([
                Iteminfo {
                    id: 5001,
                    count: 10,
                },
                Iteminfo { id: 5002, count: 5 },
                Iteminfo {
                    id: 15006,
                    count: 2,
                },
                Iteminfo {
                    id: 42000,
                    count: 3,
                },
            ]);
            bag.encode_to_vec()
        } else {
            frame.payload.clone()
        };
        frames.extend(encode_frame(frame.packet_id, frame.packet_index, &payload).unwrap());
    }
    fs::write(&fixture, frames).unwrap();
    let snapshot = Snapshot::load(&fixture, Region::Jp, 190001).unwrap();
    let (server, state_path, _, _) = common::start(&fixture, &snapshot);
    drop(server);
    let state = PlayerState::load(
        &state_path,
        Region::Jp,
        snapshot.authenticated_profile(190001).unwrap(),
        snapshot.owned_ship_ids(),
    )
    .unwrap();
    let dir = common::gamedata_dir();
    fs::write(
        dir.join("gameset.json"),
        r#"{"vow_prop_conversion":{"key_value":0,"description":[15006,15011]},"general_blueprint_list":{"key_value":0,"description":[42000]}}"#,
    )
    .unwrap();
    fs::write(
        dir.join("item_data_statistics.json"),
        r#"{"5001":{"name":"parts","compose_number":2,"target_id":5003},"5002":{"name":"sellable","price":[1,3]},"5003":{"name":"result"},"15006":{"name":"ring"},"15011":{"name":"tiara"},"42000":{"name":"blueprint box","usage":"usage_drop_appointed","usage_arg":[[2,42001,1]]},"42001":{"name":"blueprint"}}"#,
    )
    .unwrap();
    let data = GameData::load(&dir).unwrap();
    let clock = SystemClock;
    let ctx = Ctx {
        player_state: Some(&state),
        grant: None,
        snapshot: Some(&snapshot),
        gamedata: Some(&data),
        clock: &clock,
    };
    assert_eq!(
        shokaku::inventory::item_operations::compose(
            &ctx,
            Commander(190001),
            Cs15006 { id: 5001, num: 2 }
        )
        .unwrap()
        .result,
        0
    );
    assert_eq!(
        shokaku::inventory::item_operations::sell(
            &ctx,
            Commander(190001),
            Cs15008 {
                item_list: vec![Iteminfo { id: 5002, count: 5 }]
            },
        )
        .unwrap()
        .result,
        0
    );
    assert_eq!(
        shokaku::inventory::item_operations::exchange_ring(
            &ctx,
            Commander(190001),
            Cs15010 { id: 0 }
        )
        .unwrap()
        .result,
        0
    );
    let response = shokaku::inventory::item_operations::quick_exchange_blueprint(
        &ctx,
        Commander(190001),
        Cs15012 {
            use_list: vec![Cs15002 {
                id: 42000,
                count: 3,
                arg: vec![2, 42001, 1],
            }],
        },
    )
    .unwrap();
    assert_eq!(response.ret_list[0].result, 0);
    assert_eq!(
        response.ret_list[0].drop_list,
        vec![shokaku::proto::Dropinfo {
            r#type: 2,
            id: 42001,
            number: 3
        }]
    );
    let document = state.read(Some(190001), Clone::clone).unwrap();
    let inventory = Inventory::from_login(
        snapshot.payload(11003).unwrap(),
        snapshot.payload(15001).unwrap(),
    )
    .unwrap();
    let effective = inventory.effective(document.inventory.as_ref().unwrap());
    assert_eq!(effective.balance(DropKind::Item, 5001), 6);
    assert_eq!(effective.balance(DropKind::Item, 5003), 2);
    assert_eq!(effective.balance(DropKind::Item, 5002), 0);
    assert_eq!(
        effective.balance(DropKind::Resource, 1),
        inventory.balance(DropKind::Resource, 1) + 15
    );
    assert_eq!(effective.balance(DropKind::Item, 15006), 1);
    assert_eq!(effective.balance(DropKind::Item, 15011), 1);
    assert_eq!(effective.balance(DropKind::Item, 42000), 0);
    assert_eq!(effective.balance(DropKind::Item, 42001), 3);
    let _ = fs::remove_file(fixture);
    let _ = fs::remove_file(state_path);
    let _ = fs::remove_dir_all(dir);
}
