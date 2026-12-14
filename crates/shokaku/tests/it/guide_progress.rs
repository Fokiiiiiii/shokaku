use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::Cs11016,
};

#[test]
fn guide_progress_persists_and_projects_both_versions() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, mut unauth, mut auth) = common::start(&path, &snapshot);
    let request = |kind, index| {
        Cs11016 {
            guide_index: index,
            r#type: kind,
        }
        .encode_to_vec()
    };
    common::rejection_or_silence(&mut unauth, 11016, &request(0, 2));
    common::login(&mut auth);
    common::rejection_or_silence(&mut auth, 11016, &request(0, 29));
    common::rejection_or_silence(&mut auth, 11016, &request(1, 19));
    common::rejection_or_silence(&mut auth, 11016, &request(1, 20));
    let doc: shokaku::player::document::PlayerDocument =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    let guide = doc.guide_progress.unwrap();
    assert_eq!((guide.old, guide.new), (Some(29), Some(19)));
    let original = shokaku::proto::Sc11003 {
        guide_index: 3,
        new_guide_index: 4,
        ..Default::default()
    }
    .encode_to_vec();
    let projected = shokaku::player::guide_progress::project(&original, &guide).unwrap();
    let player = shokaku::proto::Sc11003::decode(projected.as_slice()).unwrap();
    assert_eq!((player.guide_index, player.new_guide_index), (29, 19));
    drop(server);
    std::fs::remove_file(state_path).unwrap();
}
