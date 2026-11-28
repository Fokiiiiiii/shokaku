use crate::{
    player::gamedata::GameData,
    ship::grant::{self as ship_grant, GrantConfig, Maximum, ShipMode, SkinMode},
};
use shokaku_core::proto::{EquipskinInfo, Shipinfo, Shipskill, Spweaponinfo, StrengthInfo};

const GROUP: u32 = 30705;
const TEMPLATE: u32 = 307054;
const SKIN: u32 = 307053;
const SKINS: [u32; 5] = [307050, 307051, 307052, 307053, 307058];
const EQUIPMENT: [u32; 5] = [85613, 49093, 28413, 1453, 1453];
const SPWEAPON: u32 = 14290;

pub fn make(data: Option<&GameData>, now: u32) -> Option<(Shipinfo, Vec<u32>)> {
    let mut ship = if let Some(data) = data.filter(|d| d.ship_group(GROUP).is_some()) {
        let mut config = GrantConfig {
            level: Maximum::Value(125),
            create_time: now,
            ..GrantConfig::default()
        };
        config.ships.mode = ShipMode::Groups;
        config.ships.groups = vec![GROUP];
        config.skins.mode = SkinMode::None;
        ship_grant::build_one(data, &config, TEMPLATE)
            .ok()?
            .ships
            .pop()?
    } else {
        Shipinfo {
            template_id: TEMPLATE,
            level: 125,
            max_level: 125,
            energy: 150,
            intimacy: 20000,
            propose: 1,
            create_time: now,
            skill_id_list: [10790, 10810]
                .into_iter()
                .map(|skill_id| Shipskill {
                    skill_id,
                    skill_lv: 10,
                    skill_exp: 0,
                })
                .collect(),
            strength_list: [0, 0, 0, 1500, 1320]
                .into_iter()
                .enumerate()
                .map(|(i, exp)| StrengthInfo {
                    id: i as u32 + 2,
                    exp,
                })
                .collect(),
            ..Default::default()
        }
    };
    ship.id = 3;
    ship.skin_id = SKIN;
    ship.equip_info_list = EQUIPMENT
        .into_iter()
        .map(|id| EquipskinInfo { id, skin_id: 0 })
        .collect();
    ship.spweapon = Some(Spweaponinfo {
        id: 1,
        template_id: SPWEAPON,
        attr_1: 10,
        attr_2: 5,
        attr_temp_1: 0,
        attr_temp_2: 0,
        effect: 902140,
        pt: 0,
    });
    let skins = data.filter(|d| d.ship_group(GROUP).is_some()).map_or_else(
        || SKINS.to_vec(),
        |d| {
            d.skins()
                .iter()
                .filter(|s| s.ship_group == GROUP)
                .map(|s| s.id)
                .collect()
        },
    );
    Some((ship, skins))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::login::{
        Region,
        new_account::{NewAccount, generate_created},
    };
    use prost::Message;
    use shokaku_core::proto::{Sc11002, Sc11003, Sc12001, Sc12010, Sc12101, Sc12201, Sc14001};

    fn check(ship: &Shipinfo) {
        assert_eq!(
            (
                ship.id,
                ship.template_id,
                ship.level,
                ship.max_level,
                ship.propose,
                ship.intimacy,
                ship.skin_id
            ),
            (3, TEMPLATE, 125, 125, 1, 20000, SKIN)
        );
        assert_eq!(
            ship.skill_id_list
                .iter()
                .map(|s| (s.skill_id, s.skill_lv))
                .collect::<Vec<_>>(),
            [(10790, 10), (10810, 10)]
        );
        assert_eq!(
            ship.strength_list
                .iter()
                .map(|s| (s.id, s.exp))
                .collect::<Vec<_>>(),
            [(2, 0), (3, 0), (4, 0), (5, 1500), (6, 1320)]
        );
        assert!(ship.transform_list.is_empty());
        assert_eq!(
            ship.equip_info_list
                .iter()
                .map(|e| e.id)
                .collect::<Vec<_>>(),
            EQUIPMENT
        );
        let special = ship.spweapon.as_ref().unwrap();
        assert_eq!(
            (special.template_id, special.attr_1, special.attr_2),
            (SPWEAPON, 10, 5)
        );
    }

    #[test]
    fn fallback_shokaku_is_fully_equipped() {
        let (ship, skins) = make(None, 1_700_000_000).unwrap();
        check(&ship);
        assert_eq!(skins, SKINS);
    }

    #[test]
    fn real_gamedata_shokaku_new_account() {
        let Ok(path) = std::env::var("SHOKAKU_TEST_GAMEDATA") else {
            eprintln!("skipped: SHOKAKU_TEST_GAMEDATA is not set");
            return;
        };
        let data = GameData::load(path).unwrap();
        assert_eq!(data.ship_statistics(TEMPLATE).unwrap().name, "翔鶴");
        assert_eq!(data.ship_template(TEMPLATE).unwrap().group_type, GROUP);
        assert_eq!(data.skin(SKIN).unwrap().name, "翔る鶴の恩返し");
        let snapshot = generate_created(
            NewAccount {
                name: "Fresh".into(),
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
        assert_eq!(ships.len(), 3);
        check(&ships[2]);
        assert_eq!(
            Sc11002::decode(snapshot.payload(11002).unwrap())
                .unwrap()
                .ship_count,
            3
        );
        assert_eq!(
            Sc11003::decode(snapshot.payload(11003).unwrap())
                .unwrap()
                .ship_count,
            3
        );
        assert!(
            Sc12010::decode(snapshot.payload(12010).unwrap())
                .unwrap()
                .ship_list
                .is_empty()
        );
        assert_eq!(
            Sc12101::decode(snapshot.payload(12101).unwrap())
                .unwrap()
                .group_list[0]
                .ship_list,
            [1]
        );
        let owned = Sc12201::decode(snapshot.payload(12201).unwrap())
            .unwrap()
            .skin_list
            .into_iter()
            .map(|s| s.id)
            .collect::<Vec<_>>();
        assert_eq!(owned, SKINS);
        let bag = Sc14001::decode(snapshot.payload(14001).unwrap()).unwrap();
        assert!(bag.equip_list.is_empty() && bag.spweapon_list.is_empty());
    }
}
