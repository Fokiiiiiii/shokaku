#[path = "new_account_shokaku.rs"]
mod shokaku;

use super::{
    Region,
    snapshot::{IDS, Snapshot},
};
use crate::{player::gamedata::GameData, protocol::Frame};
use prost::Message;
use shokaku_core::proto::*;
use std::collections::BTreeMap;

const INITIAL_INTIMACY: u32 = 5000;
const INITIAL_GUIDE: u32 = 1;
const INITIAL_SHIP_ID: u32 = 1;
const INITIAL_BUILD_SLOTS: u32 = 10;
const INITIAL_ACADEMY_LEVEL: u32 = 1;
const INITIAL_CLASS_SLOTS: u32 = 2;

pub struct NewAccount {
    pub name: String,
    pub ship_id: u32,
    pub account_id: u32,
    pub now: u32,
}

pub fn starter_ships(region: Region) -> &'static [u32; 3] {
    match region {
        Region::Jp => &[101171, 201211, 301051],
        Region::En | Region::Cn | Region::Kr | Region::Tw => &[101171, 201211, 401231],
    }
}

pub fn generate(account: NewAccount, data: &GameData, region: Region) -> Option<Snapshot> {
    generate_base(account, Some(data), region, false)
}

pub fn generate_created(account: NewAccount, data: &GameData, region: Region) -> Option<Snapshot> {
    generate_base(account, Some(data), region, true)
}

pub fn generate_created_without_data(account: NewAccount, region: Region) -> Option<Snapshot> {
    generate_base(account, None, region, true)
}

pub fn creation_sync_ready(region: Region, account_id: u32, data: Option<&GameData>) -> bool {
    starter_ships(region).iter().all(|&ship_id| {
        let account = NewAccount {
            name: "Player".into(),
            ship_id,
            account_id,
            now: 1_700_000_000,
        };
        let snapshot = match data {
            Some(data) => generate_created(account, data, region),
            None => generate_created_without_data(account, region),
        };
        let request = Frame {
            marker: 0,
            packet_id: 11001,
            packet_index: 0,
            payload: vec![8, 0],
        };
        snapshot.is_some_and(|snapshot| {
            super::projection::project_with_rules(
                &snapshot,
                account_id,
                &request,
                &crate::player::document::PlayerDocument::default(),
                1_700_000_000,
                None,
                &crate::player::rename::RenameRules::from_gamedata(data),
            )
            .is_some()
        })
    })
}

fn generate_base(
    account: NewAccount,
    data: Option<&GameData>,
    region: Region,
    created: bool,
) -> Option<Snapshot> {
    if !(if created {
        starter_ships(region).contains(&account.ship_id)
    } else {
        [101171, 201211, 301051].contains(&account.ship_id)
    }) || account.account_id == 0
        || account.now == 0
    {
        return None;
    }
    let setting = |key| match data {
        Some(data) => u32::try_from(data.gameset(key)?.key_value).ok(),
        None => match key {
            "shipyard_capacity" => Some(150),
            "equip_capacity" => Some(300),
            "commander_capacity" => Some(40),
            _ => None,
        },
    };
    let monday = super::monday_reference(region);
    let build_ship = |template_id: u32, instance_id: u32| -> Option<Shipinfo> {
        let (equipment, energy, max_level, skills) = if let Some(data) = data {
            let template = data.ship_template(template_id)?;
            data.ship(template_id)?;
            let equipment = [
                &template.equip_id_1,
                &template.equip_id_2,
                &template.equip_id_3,
            ]
            .into_iter()
            .map(|item| u32::try_from(item.as_ref()?.as_u64()?).ok())
            .collect::<Option<Vec<_>>>()?;
            (
                equipment,
                template.energy?,
                template.max_level?,
                template.buff_list.clone(),
            )
        } else {
            let (first, second, skill) = match template_id {
                101171 => (11100, 0, 10410),
                201211 => (21400, 0, 10250),
                301051 => (31200, 0, 10730),
                401231 => (42200, 0, 10530),
                106011 => (17000, 19000, 3001),
                _ => return None,
            };
            (vec![first, second, 0], 150, 70, vec![skill])
        };
        let mut equipment = equipment
            .into_iter()
            .map(|id| EquipskinInfo { id, skin_id: 0 })
            .collect();
        crate::ship::equipment_build_quick::fill_empty_slots(&mut equipment);
        Some(Shipinfo {
            id: instance_id,
            template_id,
            level: 1,
            exp: 0,
            equip_info_list: equipment,
            energy,
            state: 0,
            is_locked: 0,
            transform_list: vec![],
            skill_id_list: skills
                .iter()
                .map(|&skill_id| Shipskill {
                    skill_id,
                    skill_lv: 1,
                    skill_exp: 0,
                })
                .collect(),
            intimacy: INITIAL_INTIMACY,
            proficiency: 0,
            strength_list: vec![],
            create_time: account.now,
            skin_id: 0,
            propose: 0,
            name: None,
            change_name_timestamp: None,
            max_level,
            common_flag: None,
            activity_npc: 0,
            meta_repair_list: vec![],
            spweapon: None,
            skin_shadow_list: vec![],
            char_random_flag: vec![],
        })
    };
    let ship = build_ship(account.ship_id, INITIAL_SHIP_ID)?;
    let mut ships = vec![ship];
    if created {
        ships.push(build_ship(106011, 2)?);
    }
    let mut skins = Vec::new();
    if created {
        let (shokaku, owned_skins) = shokaku::make(data, account.now)?;
        ships.push(shokaku);
        skins = owned_skins;
    }
    let player = Sc11003 {
        id: account.account_id,
        name: account.name,
        level: 1,
        rank: 1,
        chat_room_id: 2,
        mail_storeroom_lv: 1,
        ship_bag_max: setting("shipyard_capacity")?,
        equip_bag_max: setting("equip_capacity")?,
        commander_bag_max: setting("commander_capacity")?,
        resource_list: [(1, 3000), (2, 500), (5, 5), (7, 5), (8, 4000)]
            .into_iter()
            .map(|(r#type, num)| Resource { r#type, num })
            .collect(),
        register_time: account.now,
        ship_count: ships.len() as u32,
        guide_index: INITIAL_GUIDE,
        new_guide_index: INITIAL_GUIDE,
        character: vec![Kvdata {
            key: INITIAL_SHIP_ID,
            value: 0,
        }],
        ..Default::default()
    };
    let mut frames = Vec::new();
    for &packet_id in IDS {
        let payload = match packet_id {
            11000 => Sc11000 {
                timestamp: account.now,
                monday_0oclock_timestamp: monday,
            }
            .encode_to_vec(),
            11002 => Sc11002 {
                timestamp: account.now,
                monday_0oclock_timestamp: monday,
                ship_count: ships.len() as u32,
            }
            .encode_to_vec(),
            11003 => player.encode_to_vec(),
            22001 => Sc22001 {
                oil_well_level: INITIAL_ACADEMY_LEVEL,
                gold_well_level: INITIAL_ACADEMY_LEVEL,
                class_lv: INITIAL_ACADEMY_LEVEL,
                skill_class_num: INITIAL_CLASS_SLOTS,
                ..Default::default()
            }
            .encode_to_vec(),
            12024 => Sc12024 {
                worklist_count: INITIAL_BUILD_SLOTS,
                ..Default::default()
            }
            .encode_to_vec(),
            12001 => Sc12001 {
                shiplist: ships.clone(),
            }
            .encode_to_vec(),
            12201 => Sc12201 {
                skin_list: skins.iter().map(|&id| Idtimeinfo { id, time: 0 }).collect(),
                ..Default::default()
            }
            .encode_to_vec(),
            12101 => Sc12101 {
                group_list: (if created { vec![1, 2, 11, 12] } else { vec![1] })
                    .into_iter()
                    .map(|id| FleetGroupinfo {
                        id,
                        name: String::new(),
                        ship_list: if id == 1 {
                            vec![INITIAL_SHIP_ID]
                        } else {
                            vec![]
                        },
                        commanders: vec![],
                    })
                    .collect(),
            }
            .encode_to_vec(),
            13001 if created => Sc13001 {
                chapter_list: vec![Chapterinfo {
                    id: 101,
                    ..Default::default()
                }],
                ..Default::default()
            }
            .encode_to_vec(),
            15001 if created => Sc15001 {
                item_list: [(20001, 5), (15003, 10), (50002, 10), (50001, 10)]
                    .into_iter()
                    .map(|(id, count)| Iteminfo { id, count })
                    .collect(),
                ..Default::default()
            }
            .encode_to_vec(),
            id => empty_payload(id)?,
        };
        frames.push(Frame {
            marker: 0,
            packet_id,
            packet_index: 0,
            payload,
        });
    }
    Some(Snapshot {
        ship_index: Default::default(),
        inventory: Default::default(),
        region,
        id: account.account_id,
        frames,
        owned_ship_ids: ships.iter().map(|ship| ship.id).collect(),
        ship_rename_info: BTreeMap::new(),
    })
}

fn empty_payload(id: u16) -> Option<Vec<u8>> {
    Some(match id {
        11000 => Sc11000::default().encode_to_vec(),
        11003 => Sc11003::default().encode_to_vec(),
        22300 => Sc22300::default().encode_to_vec(),
        11015 => Sc11015::default().encode_to_vec(),
        63315 => Sc63315::default().encode_to_vec(),
        11752 => Sc11752::default().encode_to_vec(),
        22001 => Sc22001::default().encode_to_vec(),
        26120 => Sc26120::default().encode_to_vec(),
        25001 => Sc25001::default().encode_to_vec(),
        17001 => Sc17001::default().encode_to_vec(),
        12024 => Sc12024::default().encode_to_vec(),
        12001 => Sc12001::default().encode_to_vec(),
        12010 => Sc12010::default().encode_to_vec(),
        12101 => Sc12101::default().encode_to_vec(),
        12201 => Sc12201::default().encode_to_vec(),
        63000 => Sc63000::default().encode_to_vec(),
        63100 => Sc63100::default().encode_to_vec(),
        64000 => Sc64000::default().encode_to_vec(),
        13001 => Sc13001::default().encode_to_vec(),
        13002 => Sc13002::default().encode_to_vec(),
        13201 => Sc13201::default().encode_to_vec(),
        16200 => Sc16200::default().encode_to_vec(),
        33114 => Sc33114::default().encode_to_vec(),
        13000 => Sc13000::default().encode_to_vec(),
        14001 => Sc14001::default().encode_to_vec(),
        14101 => Sc14101::default().encode_to_vec(),
        15001 => Sc15001::default().encode_to_vec(),
        20001 => Sc20001::default().encode_to_vec(),
        20101 => Sc20101::default().encode_to_vec(),
        11200 => Sc11200::default().encode_to_vec(),
        20201 => Sc20201::default().encode_to_vec(),
        20202 => Sc20202::default().encode_to_vec(),
        20203 => Sc20203::default().encode_to_vec(),
        20204 => Sc20204::default().encode_to_vec(),
        19001 => Sc19001 {
            lv: 1,
            floor_num: 1,
            exp_pos: 2,
            ..Sc19001::default()
        }
        .encode_to_vec(),
        28000 => Sc28000::default().encode_to_vec(),
        12031 => Sc12031::default().encode_to_vec(),
        30001 => Sc30001::default().encode_to_vec(),
        30101 => Sc30101::default().encode_to_vec(),
        50000 => Sc50000::default().encode_to_vec(),
        11210 => Sc11210::default().encode_to_vec(),
        11300 => Sc11300::default().encode_to_vec(),
        11002 => Sc11002::default().encode_to_vec(),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        login::projection::project, player::document::PlayerDocument, protocol::read_frame,
    };
    use shokaku_core::{packet::Required, wire::WireMessage};

    fn check<T: Required>(payload: &[u8]) {
        assert!(crate::wire::has_fields(payload, T::REQUIRED));
    }

    #[test]
    fn new_account_projects_initial_resources() {
        let snapshot = generate_created_without_data(
            NewAccount {
                name: "Player".into(),
                ship_id: 301051,
                account_id: 991,
                now: 1_700_000_000,
            },
            Region::Jp,
        )
        .unwrap();
        let request = Frame {
            marker: 0,
            packet_id: 11001,
            packet_index: 0,
            payload: vec![8, 0],
        };
        let output = project(
            &snapshot,
            991,
            &request,
            &PlayerDocument::default(),
            1_700_000_000,
        )
        .unwrap();
        let mut reader = output.as_slice();
        loop {
            let frame = read_frame(&mut reader).unwrap().unwrap();
            if frame.packet_id == 11003 {
                let player = Sc11003::decode(frame.payload.as_slice()).unwrap();
                assert_eq!(
                    player
                        .resource_list
                        .iter()
                        .map(|r| (r.r#type, r.num))
                        .collect::<Vec<_>>(),
                    [(1, 3000), (2, 500), (5, 5), (7, 5), (8, 4000)]
                );
                assert_eq!(
                    (
                        player.level,
                        player.exp,
                        player.ship_bag_max,
                        player.equip_bag_max,
                        player.commander_bag_max
                    ),
                    (1, 0, 150, 300, 40)
                );
                assert_eq!(
                    (player.rank, player.chat_room_id, player.mail_storeroom_lv),
                    (1, 2, 1)
                );
                break;
            }
        }
    }

    #[test]
    fn startup_checks_all_new_account_starters_through_login_completion() {
        for region in [Region::Jp, Region::En, Region::Cn, Region::Kr, Region::Tw] {
            assert!(creation_sync_ready(region, 991, None));
            for &ship_id in starter_ships(region) {
                let snapshot = generate_created_without_data(
                    NewAccount {
                        name: "Player".into(),
                        ship_id,
                        account_id: 991,
                        now: 1_700_000_000,
                    },
                    region,
                )
                .unwrap();
                let request = Frame {
                    marker: 0,
                    packet_id: 11001,
                    packet_index: 0,
                    payload: vec![8, 0],
                };
                let bytes = project(
                    &snapshot,
                    991,
                    &request,
                    &PlayerDocument::default(),
                    1_700_000_000,
                )
                .unwrap();
                let mut cursor = std::io::Cursor::new(bytes);
                let mut last = 0;
                while let Some(frame) = read_frame(&mut cursor).unwrap() {
                    last = frame.packet_id;
                }
                assert_eq!(last, 11002);
            }
        }
        assert!(!creation_sync_ready(Region::Jp, 0, None));
    }

    #[test]
    fn created_account_has_regional_starters_and_long_island() {
        let dir =
            std::env::temp_dir().join(format!("shokaku-created-account-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for (name, value) in [
            (
                "gameset.json",
                r#"{"shipyard_capacity":{"key_value":150},"equip_capacity":{"key_value":300},"commander_capacity":{"key_value":40}}"#,
            ),
            (
                "ship_data_statistics.json",
                r#"{"101171":{"name":"Laffey","nationality":1},"201211":{"name":"Javelin","nationality":2},"301051":{"name":"Ayanami","nationality":3},"401231":{"name":"Z23","nationality":4},"106011":{"name":"Long Island","nationality":1}}"#,
            ),
            (
                "ship_data_template.json",
                r#"{"101171":{"group_type":10117,"max_level":70,"energy":150,"equip_id_1":11100,"equip_id_2":0,"equip_id_3":0},"201211":{"group_type":20121,"max_level":70,"energy":150,"equip_id_1":21400,"equip_id_2":0,"equip_id_3":0},"301051":{"group_type":30105,"max_level":70,"energy":150,"equip_id_1":31200,"equip_id_2":0,"equip_id_3":0},"401231":{"group_type":40123,"max_level":70,"energy":150,"equip_id_1":11100,"equip_id_2":0,"equip_id_3":0},"106011":{"group_type":10601,"max_level":70,"energy":150,"equip_id_1":17000,"equip_id_2":19000,"equip_id_3":0}}"#,
            ),
            ("ship_skin_template.json", "{}"),
            ("item_data_statistics.json", "{}"),
        ] {
            std::fs::write(dir.join(name), value).unwrap();
        }
        let data = GameData::load(&dir).unwrap();
        for (region, accepted, rejected) in [
            (Region::Jp, 301051, 401231),
            (Region::En, 401231, 301051),
            (Region::Cn, 401231, 301051),
            (Region::Kr, 401231, 301051),
            (Region::Tw, 401231, 301051),
        ] {
            assert!(creation_sync_ready(region, 991, Some(&data)));
            let account = |ship_id| NewAccount {
                name: "Player".into(),
                ship_id,
                account_id: 991,
                now: 1_700_000_000,
            };
            assert!(generate_created(account(rejected), &data, region).is_none());
            for choice in [101171, 201211, accepted] {
                let snapshot = generate_created(account(choice), &data, region).unwrap();
                for packet_id in [11000, 11002] {
                    let frame = snapshot.frame(packet_id).unwrap();
                    let message = WireMessage::parse(&frame.payload).unwrap();
                    assert_eq!(
                        message.last_varint(2),
                        Some(u64::from(super::super::monday_reference(region)))
                    );
                }
                let ships = Sc12001::decode(snapshot.frame(12001).unwrap().payload.as_slice())
                    .unwrap()
                    .shiplist;
                assert_eq!(ships.len(), 3);
                assert_eq!((ships[0].id, ships[0].template_id), (1, choice));
                assert_eq!(
                    (
                        ships[1].id,
                        ships[1].template_id,
                        ships[1].level,
                        ships[1].intimacy
                    ),
                    (2, 106011, 1, 5000)
                );
                assert_eq!(
                    ships[1]
                        .equip_info_list
                        .iter()
                        .map(|e| e.id)
                        .collect::<Vec<_>>(),
                    [17000, 19000, 0, 0, 0]
                );
                assert_eq!(
                    Sc11002::decode(snapshot.frame(11002).unwrap().payload.as_slice())
                        .unwrap()
                        .ship_count,
                    3
                );
                assert_eq!(
                    Sc11003::decode(snapshot.frame(11003).unwrap().payload.as_slice())
                        .unwrap()
                        .ship_count,
                    3
                );
            }
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn new_account_projects_required_frames_without_previous_account_data() {
        let dir = std::env::temp_dir().join(format!("shokaku-new-account-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for (name, value) in [
            (
                "gameset.json",
                r#"{"shipyard_capacity":{"key_value":150},"equip_capacity":{"key_value":300},"commander_capacity":{"key_value":40}}"#,
            ),
            (
                "ship_data_statistics.json",
                r#"{"101171":{"name":"Laffey","nationality":1},"201211":{"name":"Javelin","nationality":2},"301051":{"name":"Ayanami","nationality":3}}"#,
            ),
            (
                "ship_data_template.json",
                r#"{"101171":{"group_type":10117,"max_level":70,"energy":150,"equip_id_1":11100,"equip_id_2":0,"equip_id_3":0,"buff_list":[10410]},"201211":{"group_type":20121,"max_level":70,"energy":150,"equip_id_1":21400,"equip_id_2":0,"equip_id_3":0,"buff_list":[10250]},"301051":{"group_type":30105,"max_level":70,"energy":150,"equip_id_1":31200,"equip_id_2":0,"equip_id_3":0,"buff_list":[10730]}}"#,
            ),
            ("ship_skin_template.json", "{}"),
            ("item_data_statistics.json", "{}"),
        ] {
            std::fs::write(dir.join(name), value).unwrap();
        }
        let data = GameData::load(&dir).unwrap();
        std::fs::remove_dir_all(dir).unwrap();
        for (ship_id, equipment, skill) in [
            (101171, 11100, 10410),
            (201211, 21400, 10250),
            (301051, 31200, 10730),
        ] {
            let base = generate(
                NewAccount {
                    name: "FreshPlayer".into(),
                    ship_id,
                    account_id: 991,
                    now: 1_700_000_000,
                },
                &data,
                Region::Jp,
            )
            .unwrap();
            let ships = Sc12001::decode(base.payload(12001).unwrap())
                .unwrap()
                .shiplist;
            assert_eq!(ships.len(), 1);
            assert_eq!(
                (
                    ships[0].template_id,
                    ships[0].equip_info_list[0].id,
                    ships[0].skill_id_list[0].skill_id
                ),
                (ship_id, equipment, skill)
            );
        }
        let snapshot = generate(
            NewAccount {
                name: "FreshPlayer".into(),
                ship_id: 101171,
                account_id: 991,
                now: 1_700_000_000,
            },
            &data,
            Region::Jp,
        )
        .unwrap();
        let request = Frame {
            marker: 0,
            packet_id: 11001,
            packet_index: 3,
            payload: vec![8, 0],
        };
        let output = project(
            &snapshot,
            991,
            &request,
            &PlayerDocument::default(),
            1_700_000_000,
        )
        .unwrap();
        if let Ok(path) = std::env::var("SHOKAKU_TEST_SNAPSHOT_FILE") {
            let old_bytes = std::fs::read(path).unwrap();
            let mut old_input = old_bytes.as_slice();
            while let Some(old_frame) = read_frame(&mut old_input).unwrap() {
                if old_frame.packet_id == 11003 {
                    let old = Sc11003::decode(old_frame.payload.as_slice()).unwrap();
                    assert_ne!(old.id, 991);
                    assert_ne!(old.name, "FreshPlayer");
                    if !old.name.is_empty() {
                        assert!(
                            !output
                                .windows(old.name.len())
                                .any(|window| window == old.name.as_bytes())
                        );
                    }
                    break;
                }
            }
        }
        let mut input = output.as_slice();
        let mut seen = Vec::new();
        while let Some(frame) = read_frame(&mut input).unwrap() {
            seen.push(frame.packet_id);
            match frame.packet_id {
                11000 => check::<Sc11000>(&frame.payload),
                11003 => check::<Sc11003>(&frame.payload),
                22300 => check::<Sc22300>(&frame.payload),
                11015 => check::<Sc11015>(&frame.payload),
                63315 => check::<Sc63315>(&frame.payload),
                11752 => check::<Sc11752>(&frame.payload),
                22001 => check::<Sc22001>(&frame.payload),
                26120 => check::<Sc26120>(&frame.payload),
                25001 => check::<Sc25001>(&frame.payload),
                17001 => check::<Sc17001>(&frame.payload),
                12024 => check::<Sc12024>(&frame.payload),
                12001 => check::<Sc12001>(&frame.payload),
                12010 => check::<Sc12010>(&frame.payload),
                12101 => check::<Sc12101>(&frame.payload),
                12201 => check::<Sc12201>(&frame.payload),
                63000 => check::<Sc63000>(&frame.payload),
                63100 => check::<Sc63100>(&frame.payload),
                64000 => check::<Sc64000>(&frame.payload),
                13001 => check::<Sc13001>(&frame.payload),
                13002 => check::<Sc13002>(&frame.payload),
                13201 => check::<Sc13201>(&frame.payload),
                16200 => check::<Sc16200>(&frame.payload),
                33114 => check::<Sc33114>(&frame.payload),
                13000 => check::<Sc13000>(&frame.payload),
                14001 => check::<Sc14001>(&frame.payload),
                14101 => check::<Sc14101>(&frame.payload),
                15001 => check::<Sc15001>(&frame.payload),
                20001 => check::<Sc20001>(&frame.payload),
                20101 => check::<Sc20101>(&frame.payload),
                11200 => check::<Sc11200>(&frame.payload),
                20201 => check::<Sc20201>(&frame.payload),
                20202 => check::<Sc20202>(&frame.payload),
                20203 => check::<Sc20203>(&frame.payload),
                20204 => check::<Sc20204>(&frame.payload),
                19001 => {
                    check::<Sc19001>(&frame.payload);
                    let dorm = Sc19001::decode(frame.payload.as_slice()).unwrap();
                    assert_eq!((dorm.lv, dorm.floor_num, dorm.exp_pos), (1, 1, 2));
                }
                28000 => check::<Sc28000>(&frame.payload),
                12031 => check::<Sc12031>(&frame.payload),
                30001 => check::<Sc30001>(&frame.payload),
                30101 => check::<Sc30101>(&frame.payload),
                50000 => check::<Sc50000>(&frame.payload),
                11210 => check::<Sc11210>(&frame.payload),
                11300 => check::<Sc11300>(&frame.payload),
                11002 => check::<Sc11002>(&frame.payload),
                _ => panic!("unexpected packet"),
            }
            if frame.packet_id == 11003 {
                let player = Sc11003::decode(frame.payload.as_slice()).unwrap();
                assert_eq!(
                    (
                        player.id,
                        player.name.as_str(),
                        player.level,
                        player.ship_count
                    ),
                    (991, "FreshPlayer", 1, 1)
                );
                assert!(player.story_list.is_empty());
                assert_eq!(
                    player
                        .resource_list
                        .iter()
                        .map(|r| (r.r#type, r.num))
                        .collect::<Vec<_>>(),
                    vec![(1, 3000), (2, 500), (5, 5), (7, 5), (8, 4000)]
                );
                assert_eq!((player.guide_index, player.new_guide_index), (1, 1));
                let fields = WireMessage::parse(&frame.payload).unwrap();
                check::<Appreciationinfo>(fields.length_delimited(36).unwrap());
                check::<LivingareaCover>(fields.length_delimited(47).unwrap());
                check::<Kvdata>(fields.repeated(9).next().unwrap().as_bytes().unwrap());
            }
            if frame.packet_id == 12001 {
                let ships = Sc12001::decode(frame.payload.as_slice()).unwrap().shiplist;
                assert_eq!(ships.len(), 1);
                assert_eq!(
                    (ships[0].id, ships[0].template_id, ships[0].level),
                    (1, 101171, 1)
                );
                assert_eq!(ships[0].equip_info_list[0].id, 11100);
                let ship_bytes = WireMessage::parse(&frame.payload).unwrap();
                let ship_payload = ship_bytes.repeated(1).next().unwrap().as_bytes().unwrap();
                check::<Shipinfo>(ship_payload);
                let fields = WireMessage::parse(ship_payload).unwrap();
                for equipment in fields.repeated(5) {
                    check::<EquipskinInfo>(equipment.as_bytes().unwrap());
                }
                for skill in fields.repeated(10) {
                    check::<Shipskill>(skill.as_bytes().unwrap());
                }
            }
            if frame.packet_id == 15001 {
                let bag = Sc15001::decode(frame.payload.as_slice()).unwrap();
                assert!(
                    bag.item_list.is_empty()
                        && bag.limit_list.is_empty()
                        && bag.item_misc_list.is_empty()
                );
            }
            if frame.packet_id == 12101 {
                let fields = WireMessage::parse(&frame.payload).unwrap();
                for group in fields.repeated(1) {
                    check::<Groupinfo>(group.as_bytes().unwrap());
                }
            }
            if frame.packet_id == 22001 {
                let fields = WireMessage::parse(&frame.payload).unwrap();
                check::<NavalacademyClass>(fields.length_delimited(7).unwrap());
            }
            if frame.packet_id == 20101 {
                let fields = WireMessage::parse(&frame.payload).unwrap();
                check::<WeeklyInfo>(fields.length_delimited(1).unwrap());
            }
        }
        assert_eq!(seen, IDS);
    }
}

#[cfg(test)]
mod real_data_tests {
    use super::*;
    #[test]
    fn real_gamedata_created_account_contains_both_ships() {
        let Ok(path) = std::env::var("SHOKAKU_TEST_GAMEDATA") else {
            eprintln!("skipped: SHOKAKU_TEST_GAMEDATA is not set");
            return;
        };
        let data = GameData::load(path).unwrap();
        let snapshot = generate_created(
            NewAccount {
                name: "Player".into(),
                ship_id: 101171,
                account_id: 991,
                now: 1_700_000_000,
            },
            &data,
            Region::Jp,
        )
        .unwrap();
        let ships = Sc12001::decode(snapshot.payload(12001).unwrap())
            .unwrap()
            .shiplist;
        assert_eq!(
            ships
                .iter()
                .map(|s| (s.id, s.template_id))
                .collect::<Vec<_>>(),
            [(1, 101171), (2, 106011), (3, 307054)]
        );
        assert_eq!(ships[1].level, 1);
        assert_eq!(ships[1].intimacy, 5000);
        assert_eq!(
            ships[1]
                .equip_info_list
                .iter()
                .map(|e| e.id)
                .collect::<Vec<_>>(),
            [17000, 19000, 0, 0, 0]
        );
        assert_eq!(
            Sc11002::decode(snapshot.payload(11002).unwrap())
                .unwrap()
                .ship_count,
            3
        );
    }
}
