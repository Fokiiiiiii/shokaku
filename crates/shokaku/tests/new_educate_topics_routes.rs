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
fn new_educate_topics_are_offered_selected_and_persisted() {
    let temp = TempDir::new();
    let path = temp.0.join("state.json");
    std::fs::write(&path, r#"{"region":"JP","account_id":77,"commander_id":77,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined"}"#).unwrap();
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
    shokaku::educate::new_lifecycle::request(&ctx, commander, proto::Cs29001 { id: 1 }).unwrap();
    let offer =
        shokaku::educate::new_lifecycle::get_topics(&ctx, commander, proto::Cs29015 { id: 1 })
            .unwrap();
    assert_eq!(offer.result, 0);
    assert_eq!(offer.chats.len(), 1);
    assert_eq!(
        shokaku::educate::new_lifecycle::get_topics(&ctx, commander, proto::Cs29015 { id: 1 })
            .unwrap()
            .chats,
        offer.chats
    );
    let choice = shokaku::educate::new_choices::select_topic(
        &ctx,
        commander,
        proto::Cs29017 {
            id: 1,
            chat_id: offer.chats[0],
        },
    )
    .unwrap();
    assert_eq!(choice.result, 0);
    assert_ne!(choice.first_node, 0);
    let saved = player
        .write(Some(77), |doc| {
            let c = doc
                .new_educate
                .as_ref()
                .unwrap()
                .characters
                .get(&1)
                .unwrap();
            let tb = proto::Tbinfo::decode(c.tb.as_slice()).unwrap();
            Ok::<_, ()>((
                c.seen_chats.clone(),
                tb.fsm.current_node,
                tb.fsm.cache[0].cache_chat[0].finished,
            ))
        })
        .unwrap()
        .ok()
        .unwrap();
    assert_eq!(saved, (offer.chats, choice.first_node, 1));
    drop(player);
    let reloaded = PlayerState::load(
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
    assert_eq!(
        reloaded
            .write(Some(77), |doc| Ok::<_, ()>(
                doc.new_educate.as_ref().unwrap().characters[&1]
                    .seen_chats
                    .clone()
            ))
            .unwrap()
            .ok()
            .unwrap(),
        saved.0
    );
}
