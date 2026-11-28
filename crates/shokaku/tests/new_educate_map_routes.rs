#[allow(dead_code)]
mod common;

use prost::Message;
use shokaku::{
    login::Region,
    network::router::{Commander, Ctx, FixedClock},
    player::{commander_lookup::AuthenticatedProfile, state::PlayerState},
    proto,
};

struct TempDir(std::path::PathBuf);

impl TempDir {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "shokaku-new-educate-map-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn new_educate_map_actions_update_persisted_state() {
    let temp = TempDir::new();
    let path = temp.0.join("state.json");
    std::fs::write(
        &path,
        r#"{"region":"JP","account_id":77,"commander_id":77,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined"}"#,
    )
    .unwrap();
    let player = PlayerState::load(
        &path,
        Region::Jp,
        AuthenticatedProfile {
            account_id: 77,
            commander_id: 77,
            level: 1,
        },
        &Default::default(),
    )
    .unwrap();
    let clock = FixedClock(100);
    let ctx = Ctx {
        player_state: Some(&player),
        grant: None,
        snapshot: None,
        gamedata: None,
        clock: &clock,
    };
    let commander = Commander(77);
    assert_eq!(
        shokaku::educate::new_lifecycle::request(&ctx, commander, proto::Cs29001 { id: 1 })
            .unwrap()
            .result,
        0
    );
    assert!(matches!(
        player.write(Some(77), |doc| {
            let character = doc
                .new_educate
                .as_mut()
                .unwrap()
                .characters
                .get_mut(&1)
                .unwrap();
            let mut tb = proto::Tbinfo::decode(character.tb.as_slice()).unwrap();
            tb.fsm.system_no = 4;
            tb.fsm.current_node = 0;
            tb.fsm.cache[0].cache_site = vec![proto::Tbfsmcachesite {
                events: vec![4101],
                shops: vec![1],
                buys: Vec::new(),
                state: proto::Kvdata { key: 0, value: 0 },
                character_this_round: Vec::new(),
                refresh_count: 0,
            }];
            tb.site.characters = vec![1];
            tb.site.works = vec![1, 4];
            tb.res
                .resource
                .iter_mut()
                .find(|v| v.key == 3)
                .unwrap()
                .value = 200;
            character.tb = tb.encode_to_vec();
            Ok::<_, ()>(())
        }),
        Some(Ok(()))
    ));

    let event = shokaku::educate::new_packets::map_event(
        &ctx,
        commander,
        proto::Cs29064 { id: 1, event: 4101 },
    )
    .unwrap();
    assert_eq!(event.result, 0);
    assert_eq!(event.first_node, 4_101_001);

    assert!(matches!(
        player.write(Some(77), |doc| {
            let character = doc
                .new_educate
                .as_mut()
                .unwrap()
                .characters
                .get_mut(&1)
                .unwrap();
            let mut tb = proto::Tbinfo::decode(character.tb.as_slice()).unwrap();
            tb.fsm.current_node = 0;
            tb.fsm.cache[0].cache_site[0].state = proto::Kvdata { key: 0, value: 0 };
            tb.fsm.cache[0].cache_site[0].events = vec![4101];
            character.tb = tb.encode_to_vec();
            Ok::<_, ()>(())
        }),
        Some(Ok(()))
    ));
    assert_eq!(
        shokaku::educate::new_packets::shopping(
            &ctx,
            commander,
            proto::Cs29066 {
                id: 1,
                shop: 1,
                num: 1,
            },
        )
        .unwrap()
        .result,
        0
    );

    assert!(matches!(
        player.write(Some(77), |doc| {
            let character = doc
                .new_educate
                .as_mut()
                .unwrap()
                .characters
                .get_mut(&1)
                .unwrap();
            let mut tb = proto::Tbinfo::decode(character.tb.as_slice()).unwrap();
            tb.fsm.current_node = 0;
            tb.fsm.cache[0].cache_site[0].state = proto::Kvdata { key: 0, value: 0 };
            character.tb = tb.encode_to_vec();
            Ok::<_, ()>(())
        }),
        Some(Ok(()))
    ));
    assert_eq!(
        shokaku::educate::new_packets::map_ship(
            &ctx,
            commander,
            proto::Cs29068 {
                id: 1,
                character: 1,
            },
        )
        .unwrap()
        .result,
        0
    );

    assert!(matches!(
        player.write(Some(77), |doc| {
            let character = doc
                .new_educate
                .as_mut()
                .unwrap()
                .characters
                .get_mut(&1)
                .unwrap();
            let mut tb = proto::Tbinfo::decode(character.tb.as_slice()).unwrap();
            tb.fsm.current_node = 0;
            tb.fsm.cache[0].cache_site[0].state = proto::Kvdata { key: 0, value: 0 };
            character.tb = tb.encode_to_vec();
            Ok::<_, ()>(())
        }),
        Some(Ok(()))
    ));
    assert_eq!(
        shokaku::educate::new_packets::upgrade_normal(
            &ctx,
            commander,
            proto::Cs29070 { id: 1, work_id: 1 },
        )
        .unwrap()
        .result,
        0
    );
}
