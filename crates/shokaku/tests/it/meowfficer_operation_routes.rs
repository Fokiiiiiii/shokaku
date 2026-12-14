use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs25028, Cs25030, Sc25029, Sc25031},
    protocol::read_frame,
};

#[test]
fn cat_operation_persists_and_rejects_repeat() {
    let Some(snapshot) = common::rewrite_fixture_custom(10, 2, false, |_| {}) else {
        return;
    };
    let profile = Snapshot::load(&snapshot, Region::Jp, 190001)
        .unwrap()
        .authenticated_profile(190001)
        .unwrap();
    let root = common::gamedata_dir();
    std::fs::write(
        root.join("commander_data_template.json"),
        r#"{"22021":{"id":22021,"rarity":3,"skill_id":22021}}"#,
    )
    .unwrap();
    let state = root.join("state.json");
    crate::support::state::write(&state, serde_json::json!({"region":"JP","account_id":190001,"commander_id":profile.commander_id,"guild_membership":"not_joined","exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"meowfficer":{"commanders":{"7":{"template_id":22021,"level":1,"exp":0,"is_locked":0,"ability_time":0,"used_pt":0,"rename_time":0,"home_clean_time":null,"home_play_time":null,"home_feed_time":null}}}}).to_string()).unwrap();
    let (server, _, mut client) = common::launch(&snapshot, &state, Some(&root));
    common::login(&mut client);
    common::send(
        &mut client,
        25030,
        1,
        &Cs25030 {
            slotidx: 1,
            commander_id: 7,
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc25031::decode(read_frame(&mut client).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    for (index, expected) in [(2, 0), (3, 1)] {
        common::send(
            &mut client,
            25028,
            index,
            &Cs25028 { r#type: 2 }.encode_to_vec(),
        );
        assert_eq!(
            Sc25029::decode(read_frame(&mut client).unwrap().unwrap().payload.as_slice())
                .unwrap()
                .result,
            expected
        );
    }
    drop(client);
    drop(server);
    let saved: shokaku::player::document::PlayerDocument =
        serde_json::from_slice(&crate::support::state::read(&state).unwrap()).unwrap();
    let cats = saved.meowfficer.unwrap();
    assert_eq!(
        (cats.commanders[&7].level, cats.commanders[&7].exp),
        (2, 150)
    );
    assert_eq!(cats.home.unwrap().exp, 10);
    std::fs::remove_file(snapshot).unwrap();
    std::fs::remove_dir_all(root).unwrap();
}
