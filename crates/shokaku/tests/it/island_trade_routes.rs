use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};

#[test]
fn island_trade_routes_persist() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let base = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let id = base.authenticated_profile(190001).unwrap().commander_id;
    let (server, state_path, _, mut auth) = common::start(&path, &base);
    common::login(&mut auth);
    common::send(
        &mut auth,
        21200,
        1,
        &Cs21200 { island_id: id }.encode_to_vec(),
    );
    let mut island =
        Sc21201::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    drop(auth);
    drop(server);
    island.island.public_data.treasure.price_list = vec![PbTreHistoryPrice {
        timestamp: 1,
        price: 200,
    }];
    island
        .island
        .private_data
        .as_mut()
        .unwrap()
        .item_list
        .push(PbIslandItem {
            id: 1,
            num: 100_000,
        });
    let mut doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    doc["island"]["snapshot"] = serde_json::to_value(island.encode_to_vec()).unwrap();
    crate::support::state::write(&state_path, serde_json::to_vec(&doc).unwrap()).unwrap();
    let data = common::gamedata_dir();
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    common::send(
        &mut auth,
        21215,
        2,
        &Cs21215 { island_id: id }.encode_to_vec(),
    );
    let update = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((update.packet_id, update.packet_index), (21242, 0));
    let update = Sc21242::decode(update.payload.as_slice()).unwrap();
    assert_eq!(update.island_id, id);
    assert!(update.today_price.timestamp > 1);
    common::send(
        &mut auth,
        21243,
        2,
        &Cs21243 { island_id: id }.encode_to_vec(),
    );
    let price =
        Sc21244::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert!((200..=850).contains(&price.today_price.price));
    assert_eq!(price.today_price, update.today_price);
    common::send(
        &mut auth,
        21240,
        3,
        &Cs21240 {
            island_id: id,
            r#type: 1,
            num: 2,
        }
        .encode_to_vec(),
    );
    let trade =
        Sc21241::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(trade.result, 0);
    assert_eq!(trade.drop_list[0].number, 2);
    common::send(
        &mut auth,
        21240,
        4,
        &Cs21240 {
            island_id: id,
            r#type: 2,
            num: 1,
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc21241::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(
        &mut auth,
        21245,
        5,
        &Cs21245 {
            friend_list: vec![123],
            map_id: 1004,
            price: price.today_price.price,
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc21246::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(
        &mut auth,
        21300,
        6,
        &Cs21300 { open_flag: 1 }.encode_to_vec(),
    );
    assert_eq!(
        Sc21301::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    drop(auth);
    drop(server);
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    common::send(
        &mut auth,
        21200,
        7,
        &Cs21200 { island_id: id }.encode_to_vec(),
    );
    let saved =
        Sc21201::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(saved.island.public_data.treasure.week_buy_num, 2);
    assert_eq!(saved.island.public_data.treasure.invite_list, vec![123]);
    let private = saved.island.private_data.unwrap();
    assert_eq!(private.open_flag, 1);
    assert_eq!(
        private.item_list.iter().find(|i| i.id == 9900).unwrap().num,
        1
    );
    drop(auth);
    drop(server);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}
