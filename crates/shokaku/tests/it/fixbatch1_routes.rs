use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::{encode_frame, read_frame},
};
use shokaku_core::wire::WireMessage;
use std::{fs, net::TcpStream};

fn request<T: Message + Default>(client: &mut TcpStream, packet: u16, body: impl Message) -> T {
    common::send(client, packet, packet, &body.encode_to_vec());
    let response = read_frame(client).unwrap().unwrap();
    assert_eq!(
        (response.packet_id, response.packet_index),
        (packet + 1, packet)
    );
    T::decode(response.payload.as_slice()).unwrap()
}

#[test]
fn imported_account_can_remould_open_tactics_feed_decorate_learn_and_compose() {
    let Some(fixture) = common::rewrite_fixture(100, 10, false) else {
        return;
    };
    let dir = common::gamedata_dir();
    for (file, contents) in [
        (
            "ship_data_template",
            r#"{"1001":{"group_type":10,"star":2,"buff_list":[501,502],"buff_list_display":[501,502]}}"#,
        ),
        (
            "ship_data_statistics",
            r#"{"1001":{"name":"Hardy","nationality":2,"rarity":3}}"#,
        ),
        (
            "ship_data_trans",
            r#"{"10":{"transform_list":[[[3,9601]]]}}"#,
        ),
        (
            "transform_data_template",
            r#"{"9601":{"max_level":1,"use_gold":400,"use_item":[[[18001,2]]]}}"#,
        ),
        (
            "item_data_statistics",
            r#"{"50001":{"name":"Food","usage":"usage_food","usage_arg":[1000]},"17003":{"name":"Material"}}"#,
        ),
        (
            "shop_template",
            r#"{"50004":{"type":2,"effect_args":[50001],"num":1,"resource_type":2,"resource_num":10},"50005":{"type":2,"effect_args":[50001],"num":1,"resource_type":2,"resource_num":10,"time":[[[2000,1,1],[0,0,0]],[[2000,1,2],[0,0,0]]]},"50006":{"type":2,"effect_args":[17003],"num":1,"resource_type":2,"resource_num":10}}"#,
        ),
        ("dorm_data_template", r#"{"1":{"capacity":40000}}"#),
        (
            "furniture_init_data_template",
            r#"{"1101":{"x":8,"y":8,"dir":1}}"#,
        ),
        (
            "commander_data_template",
            r#"{"960011":{"id":960011,"rarity":5,"skill_id":960011,"ability_refresh_type":1,"ability_show":[901,902,903,131,132]}}"#,
        ),
        (
            "commander_ability_template",
            r#"{"901":{"id":901,"group_id":90,"worth":1,"next":902},"902":{"id":902,"group_id":90,"worth":2,"next":903},"903":{"id":903,"group_id":90,"worth":3,"next":0},"131":{"id":131,"group_id":13,"worth":1,"next":132},"132":{"id":132,"group_id":13,"worth":2,"next":0}}"#,
        ),
        ("equip_data_template", r#"{"500":{}}"#),
        (
            "compose_data_template",
            r#"{"10":{"equip_id":500,"material_id":17003,"material_num":1,"gold_num":20}}"#,
        ),
    ] {
        fs::write(dir.join(format!("{file}.json")), contents).unwrap();
    }
    let bytes = fs::read(&fixture).unwrap();
    let mut input = bytes.as_slice();
    let mut output = Vec::new();
    let mut ship_id = 0;
    while let Some(frame) = read_frame(&mut input).unwrap() {
        let payload = match frame.packet_id {
            11003 => {
                let mut player = Sc11003::decode(frame.payload.as_slice()).unwrap();
                player.equip_bag_max = 300;
                player
                    .resource_list
                    .retain(|row| !matches!(row.r#type, 1 | 2));
                player.resource_list.extend([
                    Resource {
                        r#type: 1,
                        num: 5000,
                    },
                    Resource {
                        r#type: 2,
                        num: 100,
                    },
                ]);
                player.encode_to_vec()
            }
            12001 => {
                let mut ships = WireMessage::parse(&frame.payload).unwrap();
                let entry = ships
                    .fields
                    .iter_mut()
                    .find(|field| field.tag == 1)
                    .unwrap();
                ship_id = WireMessage::parse(entry.value.as_bytes().unwrap())
                    .unwrap()
                    .last_varint(1)
                    .unwrap() as u32;
                let ship = Shipinfo {
                    id: ship_id,
                    template_id: 1001,
                    level: 10,
                    skill_id_list: vec![Shipskill {
                        skill_id: 501,
                        skill_lv: 6,
                        skill_exp: 30,
                    }],
                    ..Default::default()
                };
                let mut legacy = WireMessage::parse(&ship.encode_to_vec()).unwrap();
                legacy.fields.retain(|field| field.tag != 7);
                legacy.set_length_delimited(7, vec![8, 0]);
                entry.value = shokaku_core::wire::WireValue::LengthDelimited(legacy.encode());
                ships.encode()
            }
            14001 => Sc14001 {
                equip_list: vec![Equipinfo {
                    id: 500,
                    count: 4533,
                }],
                ..Default::default()
            }
            .encode_to_vec(),
            15001 => {
                let mut bag = Sc15001::decode(frame.payload.as_slice()).unwrap();
                bag.item_list
                    .retain(|item| !matches!(item.id, 17003 | 18001 | 50001));
                bag.item_list.extend([
                    Iteminfo {
                        id: 17003,
                        count: 1,
                    },
                    Iteminfo {
                        id: 18001,
                        count: 2,
                    },
                ]);
                bag.encode_to_vec()
            }
            19001 => Sc19001 {
                lv: 1,
                floor_num: 1,
                food: 39_500,
                furniture_id_list: vec![Furnitureinfo {
                    id: 100088,
                    count: 1,
                    get_time: Some(5),
                }],
                ..Default::default()
            }
            .encode_to_vec(),
            25001 => Sc25001 {
                commanders: vec![Commanderinfo {
                    id: 7,
                    template_id: 960011,
                    level: 30,
                    used_pt: 5,
                    ability: vec![901, 131],
                    ability_origin: vec![901, 131],
                    ..Default::default()
                }],
                ..Default::default()
            }
            .encode_to_vec(),
            _ => frame.payload,
        };
        output.extend(encode_frame(frame.packet_id, frame.packet_index, &payload).unwrap());
    }
    fs::write(&fixture, output).unwrap();
    let snapshot = Snapshot::load(&fixture, Region::Jp, 190001).unwrap();
    let (server, state_path, _, _) = common::start(&fixture, &snapshot);
    drop(server);

    let (server, _, mut client) = common::launch(&fixture, &state_path, Some(&dir));
    common::login(&mut client);
    common::send(&mut client, 11001, 8, &[8, 0]);
    let mut seen = [false; 3];
    while !seen.iter().all(|seen| *seen) {
        let frame = read_frame(&mut client).unwrap().unwrap();
        match frame.packet_id {
            11003 => {
                assert_eq!(
                    Sc11003::decode(frame.payload.as_slice())
                        .unwrap()
                        .equip_bag_max,
                    4833
                );
                seen[0] = true;
            }
            12001 => {
                let list = WireMessage::parse(&frame.payload).unwrap();
                let ship = WireMessage::parse(list.repeated(1).next().unwrap().as_bytes().unwrap())
                    .unwrap();
                assert_eq!(ship.last_varint(1), Some(u64::from(ship_id)));
                let skills: Vec<_> = ship
                    .repeated(10)
                    .map(|value| Shipskill::decode(value.as_bytes().unwrap()).unwrap())
                    .collect();
                assert_eq!(
                    skills,
                    [
                        Shipskill {
                            skill_id: 501,
                            skill_lv: 6,
                            skill_exp: 30
                        },
                        Shipskill {
                            skill_id: 502,
                            skill_lv: 1,
                            skill_exp: 0
                        },
                    ]
                );
                seen[1] = true;
            }
            19001 => {
                let dorm = Sc19001::decode(frame.payload.as_slice()).unwrap();
                assert!(dorm.furniture_id_list.iter().any(|row| row.id == 1101));
                assert!(dorm.furniture_id_list.iter().any(|row| row.id == 100088));
                seen[2] = true;
            }
            _ => {}
        }
    }
    while read_frame(&mut client).unwrap().unwrap().packet_id != 11002 {}
    let remould = request::<Sc12012>(
        &mut client,
        12011,
        Cs12011 {
            ship_id,
            remould_id: 9601,
            material_id: Vec::new(),
        },
    );
    assert_eq!(remould.result, 0);

    for id in [50005, 50006] {
        let rejected = request::<Sc16002>(&mut client, 16001, Cs16001 { id, number: 1 });
        assert_eq!(rejected.result, 4400);
        assert!(rejected.drop_list.is_empty());
    }

    let food = request::<Sc16002>(
        &mut client,
        16001,
        Cs16001 {
            id: 50004,
            number: 1,
        },
    );
    assert_eq!(food.result, 0);
    assert_eq!(
        food.drop_list,
        [Dropinfo {
            r#type: 2,
            id: 50001,
            number: 1
        }]
    );
    assert_eq!(
        request::<Sc15003>(
            &mut client,
            15002,
            Cs15002 {
                id: 50001,
                count: 1,
                arg: vec![]
            }
        )
        .result,
        0
    );

    let layout = Cs19008 {
        floor: 1,
        furniture_put_list: vec![Furnitureputinfo {
            id: "1101".into(),
            x: 8,
            y: 8,
            dir: 1,
            ..Default::default()
        }],
    };
    common::send(&mut client, 19008, 9, &layout.encode_to_vec());
    let visit = request::<Sc19025>(&mut client, 19024, Cs19024 { r#type: 0 });
    assert_eq!(
        visit.furniture_put_list[0].furniture_put_list,
        layout.furniture_put_list
    );

    let talent = request::<Sc25011>(&mut client, 25010, Cs25010 { commanderid: 7 });
    assert_eq!((talent.result, talent.abilityid), (0, vec![902]));
    assert_eq!(
        request::<Sc25013>(
            &mut client,
            25012,
            Cs25012 {
                commanderid: 7,
                targetid: 902,
                replaceid: 0
            }
        )
        .result,
        0
    );
    assert_eq!(
        request::<Sc14007>(&mut client, 14006, Cs14006 { id: 10, num: 1 }).result,
        0
    );

    let saved: shokaku::player::document::PlayerDocument =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    let dorm = Sc19001::decode(saved.backyard.unwrap().snapshot.as_slice()).unwrap();
    assert_eq!(dorm.food, 40_000);
    let row = WireMessage::parse(&saved.ship_rows[&ship_id].body).unwrap();
    let transforms: Vec<_> = row
        .repeated(9)
        .map(|v| TransformInfo::decode(v.as_bytes().unwrap()).unwrap())
        .collect();
    assert_eq!(transforms, [TransformInfo { id: 9601, level: 1 }]);
    assert_eq!(saved.equipment.unwrap().counts[&500], 4534);

    drop((client, server));
    fs::remove_file(fixture).unwrap();
    fs::remove_file(state_path).unwrap();
    fs::remove_dir_all(dir).unwrap();
}
