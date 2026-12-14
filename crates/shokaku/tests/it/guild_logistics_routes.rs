use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs62002, Cs62007, Cs62009, Cs62011, Sc62003, Sc62005, Sc62008, Sc62010, Sc62012},
    protocol::read_frame,
};

#[test]
fn guild_donation_supply_purchase_award_and_capital_logs_follow_lua_flow() {
    let Some(path) = common::rewrite_fixture_custom(100, 0, false, |commander| {
        commander
            .resource_list
            .retain(|resource| resource.r#type != 1);
        commander.resource_list.push(shokaku::proto::Resource {
            r#type: 1,
            num: 100_000,
        });
    }) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let mut document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    document["guild_membership"] = serde_json::json!("joined");
    crate::support::state::write(&state_path, serde_json::to_vec(&document).unwrap()).unwrap();
    let (server, unauth, mut auth) = common::launch(&path, &state_path, None);
    drop(unauth);
    common::login(&mut auth);

    common::send(&mut auth, 62002, 71, &Cs62002 { id: 1 }.encode_to_vec());
    let donation =
        Sc62003::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(donation.result, 0);
    assert_eq!(donation.donate_tasks.len(), 3);

    let push = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(push.packet_id, 62019);
    assert_eq!(
        shokaku::wire::WireMessage::parse(&push.payload)
            .unwrap()
            .varint(4),
        Some(1)
    );
    for (index, expected) in [(81, 0), (82, 1)] {
        let mut cancel = shokaku::wire::WireMessage::default();
        cancel.set_varint(1, 1000);
        common::send(&mut auth, 62026, index, &cancel.encode());
        let reply = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!((reply.packet_id, reply.packet_index), (62027, index));
        assert_eq!(
            shokaku::wire::WireMessage::parse(&reply.payload)
                .unwrap()
                .varint(1),
            Some(expected),
        );
    }
    common::send(&mut auth, 62007, 72, &Cs62007 { r#type: 0 }.encode_to_vec());
    let purchase =
        Sc62008::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(purchase.result, 0);
    let benefit =
        Sc62005::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert!(benefit.benefit_finish_time > 0);

    common::send(&mut auth, 62009, 73, &Cs62009 { r#type: 0 }.encode_to_vec());
    let award =
        Sc62010::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(award.result, 0);
    assert_eq!(award.drop_list.len(), 1);
    assert_eq!(award.drop_list[0].id, 8);
    assert_eq!(award.drop_list[0].number, 30);

    common::send(&mut auth, 62011, 74, &Cs62011 { r#type: 0 }.encode_to_vec());
    let logs = Sc62012::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(logs.result, 0);
    assert_eq!(logs.inclog.len(), 1);
    assert_eq!(logs.inclog[0].event_target, [1]);
    assert_eq!(logs.declog.len(), 1);
    assert_eq!(logs.declog[0].event_type, 2);
    assert_eq!(logs.inclog[0].name, logs.declog[0].name);
    let profile = shokaku::proto::Sc11003::decode(snapshot.payload(11003).unwrap()).unwrap();
    assert_eq!(logs.inclog[0].name, profile.name);

    drop((server, auth));
    let stored: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(stored["guild_logistics"]["donate_count"], 1);
    assert_eq!(stored["guild_logistics"]["liveness"], 10);
    assert_eq!(stored["guild_logistics"]["capital"], 17_001);
    assert_eq!(
        stored["guild_weekly_technology"]["research_progress"]["1000"],
        2
    );
    assert_eq!(stored["guild_weekly_technology"]["research_stopped"], true);
    assert_eq!(
        stored["guild_weekly_technology"]["technology_changes_today"],
        1
    );
    assert_eq!(stored["guild_logistics"]["supply_claim_count"], 1);
    assert_eq!(stored["inventory"]["deltas"].as_array().unwrap().len(), 2);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_file(path).unwrap();
}
