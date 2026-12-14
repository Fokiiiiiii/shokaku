use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs25026, Cs25030, Sc25027, Sc25031},
    protocol::read_frame,
};

#[test]
fn cat_placement_is_saved_and_visible_in_home() {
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
    for (index, slot, result) in [(1, 2, 1), (2, 1, 0)] {
        common::send(
            &mut client,
            25030,
            index,
            &Cs25030 {
                slotidx: slot,
                commander_id: 7,
            }
            .encode_to_vec(),
        );
        let frame = read_frame(&mut client).unwrap().unwrap();
        assert_eq!(frame.packet_id, 25031);
        assert_eq!(
            Sc25031::decode(frame.payload.as_slice()).unwrap().result,
            result
        );
    }
    common::send(
        &mut client,
        25026,
        3,
        &Cs25026 { r#type: 0 }.encode_to_vec(),
    );
    let home =
        Sc25027::decode(read_frame(&mut client).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(home.slots[0].commander_id, 7);
    drop(client);
    drop(server);
    let saved: shokaku::player::document::PlayerDocument =
        serde_json::from_slice(&crate::support::state::read(&state).unwrap()).unwrap();
    assert_eq!(
        saved.meowfficer.unwrap().home.unwrap().slots[0].commander_id,
        7
    );
    std::fs::remove_file(snapshot).unwrap();
    std::fs::remove_dir_all(root).unwrap();
}
