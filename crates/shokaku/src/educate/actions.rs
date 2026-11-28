use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    player::store::StoreError,
    proto::{
        ChildDrop, ChildPlanResult, ChildTime, Cs27002, Cs27004, Cs27006, Cs27008, Sc27003,
        Sc27005, Sc27007, Sc27009,
    },
};
use prost::Message;
use std::collections::BTreeSet;

const INVALID: u32 = 1;
const PLAY_PLANS: u32 = 1;
const UPGRADE_FAVOR: u32 = 0;
const DROP_ATTR: u32 = 1;
const DROP_RESOURCE: u32 = 2;
const RES_MONEY: u32 = 1;
const RES_MOOD: u32 = 2;
const RES_SITE: u32 = 3;
const RES_FAVOR: u32 = 4;
const MAX_RESOURCE: u32 = 99_999;
const WEEKLY_PLAN_DROPS: [(u32, u32, i32); 6] = [
    (DROP_ATTR, 101, 2),
    (DROP_ATTR, 102, 2),
    (DROP_RESOURCE, RES_MONEY, 5),
    (DROP_RESOURCE, RES_MOOD, 5),
    (DROP_RESOURCE, RES_FAVOR, 10),
    (DROP_ATTR, 201, 2),
];
const FAVOR_EXP: [u32; 6] = [50, 50, 50, 100, 100, 200];
const FAVOR_MAX_LEVEL: u32 = 7;
const ENDING_TIME: ChildTime = ChildTime {
    month: 14,
    week: 4,
    day: 7,
};

const OPTION_BRANCHES: &[(u32, u32)] = &[
    (1103, 11031),
    (1104, 11041),
    (1105, 11051),
    (1106, 11061),
    (1107, 11071),
    (1108, 11042),
    (1109, 11043),
    (1110, 11044),
    (1112, 11120),
    (1202, 12021),
    (1204, 12041),
    (1205, 12051),
    (1206, 12061),
    (1207, 12071),
    (1211, 12111),
    (1212, 12121),
    (1213, 12020),
    (1304, 13041),
    (1305, 13051),
    (1306, 13061),
    (1307, 13071),
    (1308, 13081),
    (1309, 13091),
    (1310, 13101),
    (1311, 13111),
    (1312, 13112),
    (1313, 13113),
    (1314, 13114),
    (1315, 13115),
    (1316, 13116),
    (1317, 13117),
    (1318, 13118),
    (1319, 13119),
    (1320, 13120),
    (1321, 13211),
    (1403, 14030),
    (1404, 14041),
    (1405, 14051),
    (1406, 14061),
    (1411, 14111),
    (1412, 14121),
    (1413, 14131),
    (1414, 14141),
    (1415, 14151),
    (1416, 14161),
    (1417, 14171),
    (1418, 14181),
    (1419, 14191),
    (1420, 14201),
    (1501, 15011),
    (1502, 15021),
    (1503, 15031),
    (1504, 15031),
    (1601, 16011),
    (1602, 16021),
    (1603, 16031),
    (1604, 16041),
    (1605, 16051),
    (1606, 16061),
    (1607, 16062),
    (1608, 16063),
    (1609, 16064),
    (1701, 17011),
    (1702, 17021),
    (1705, 17051),
    (1706, 17061),
    (1707, 17071),
    (1708, 17081),
    (1709, 17091),
    (1710, 17101),
    (1711, 17111),
    (1712, 17121),
    (1713, 17131),
    (1714, 17141),
    (1715, 17151),
    (1716, 17161),
    (1717, 17171),
    (1718, 17091),
    (1719, 17101),
    (1720, 17111),
    (1721, 17091),
    (1722, 17101),
    (1723, 17111),
    (11032, 110320),
    (11033, 110330),
    (11122, 111220),
    (11123, 111230),
    (12042, 120420),
    (12043, 120430),
    (12112, 121120),
    (12113, 121150),
    (12122, 121220),
    (12123, 121230),
    (12132, 121320),
    (12133, 121330),
    (13042, 130420),
    (13043, 130430),
    (13112, 131121),
    (13122, 131122),
    (13132, 131123),
    (13142, 131124),
    (13152, 131125),
    (13162, 131126),
    (13172, 131127),
    (13182, 131128),
    (13192, 131129),
    (13202, 131130),
    (14032, 140320),
    (14033, 140330),
    (14112, 141121),
    (14122, 141122),
    (14132, 141123),
    (14142, 141124),
    (14152, 141125),
    (14162, 141126),
    (14172, 141127),
    (14182, 141128),
    (14192, 141129),
    (14202, 141130),
    (16012, 160121),
    (16013, 160131),
    (16022, 160220),
    (16023, 160230),
    (17012, 170121),
    (17013, 170131),
    (17022, 170221),
    (17023, 170231),
    (17052, 170520),
    (17053, 170530),
];
pub struct ExecutePlans;
impl Packet for ExecutePlans {
    const REQUEST: u16 = 27002;
    const RESPONSE: u16 = 27003;
    type Request = Cs27002;
    type Response = Sc27003;
}

pub struct MapSite;
impl Packet for MapSite {
    const REQUEST: u16 = 27004;
    const RESPONSE: u16 = 27005;
    type Request = Cs27004;
    type Response = Sc27005;
}

pub struct UpgradeFavor;
impl Packet for UpgradeFavor {
    const REQUEST: u16 = 27006;
    const RESPONSE: u16 = 27007;
    type Request = Cs27006;
    type Response = Sc27007;
}

pub struct TriggerEnd;
impl Packet for TriggerEnd {
    const REQUEST: u16 = 27008;
    const RESPONSE: u16 = 27009;
    type Request = Cs27008;
    type Response = Sc27009;
}

pub fn execute_plans(ctx: &Ctx<'_>, commander: Commander, request: Cs27002) -> Option<Sc27003> {
    let mut response = Sc27003 {
        result: INVALID,
        plan_results: Vec::new(),
        events: Vec::new(),
    };
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        if request.r#type != PLAY_PLANS {
            return Err(INVALID);
        }
        let mut child = child_mut(document)?;
        if child.is_ending != 0 {
            return Err(INVALID);
        }

        for (index, (kind, id, amount)) in WEEKLY_PLAN_DROPS.iter().enumerate() {
            let drop = ChildDrop {
                r#type: *kind,
                id: *id,
                number: *amount,
            };
            apply_drop(&mut child, &drop);
            response.plan_results.push(ChildPlanResult {
                day: index as u32 + 1,
                index: 1,
                plan_drops: vec![drop],
                event_drops: Vec::new(),
                spec_event_drops: Vec::new(),
            });
        }
        child.cur_time = next_week(&child.cur_time);
        child.site_number = child.site_number.saturating_add(2).min(4);
        child.plans.clear();
        document.educate = Some(child.encode_to_vec());
        Ok(())
    })?;
    response.result = store_result(result);
    if response.result != 0 {
        response.plan_results.clear();
    }
    Some(response)
}

pub fn map_site(ctx: &Ctx<'_>, commander: Commander, request: Cs27004) -> Option<Sc27005> {
    let mut response = Sc27005 {
        result: INVALID,
        drops: Vec::new(),
        event_drops: Vec::new(),
        events: Vec::new(),
        branch_id: 0,
    };
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        if request.siteid == 0 || request.optionid == 0 {
            return Err(INVALID);
        }
        let Some((_, branch_id)) = OPTION_BRANCHES
            .iter()
            .find(|(option_id, _)| *option_id == request.optionid)
        else {
            return Err(INVALID);
        };
        let mut child = child_mut(document)?;
        if child.is_ending != 0 || child.site_number == 0 {
            return Err(INVALID);
        }
        child.site_number -= 1;
        if let Some(record) = child
            .option_records
            .iter_mut()
            .find(|record| record.id == request.optionid)
        {
            record.count = record.count.saturating_add(1);
        } else {
            child.option_records.push(crate::proto::ChildOptionRecord {
                id: request.optionid,
                count: 1,
            });
        }
        child.mood = child.mood.saturating_add(2).min(100);
        document.educate = Some(child.encode_to_vec());
        response.branch_id = *branch_id;
        Ok(())
    })?;
    response.result = store_result(result);
    Some(response)
}

pub fn upgrade_favor(ctx: &Ctx<'_>, commander: Commander, request: Cs27006) -> Option<Sc27007> {
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        if request.r#type != UPGRADE_FAVOR {
            return Err(INVALID);
        }
        let mut child = child_mut(document)?;
        let level = child.favor.lv;
        let Some(threshold) = level
            .checked_sub(1)
            .and_then(|index| FAVOR_EXP.get(index as usize))
        else {
            return Err(INVALID);
        };
        if level >= FAVOR_MAX_LEVEL || child.favor.exp < *threshold {
            return Err(INVALID);
        }
        child.favor.lv += 1;
        child.favor.exp -= *threshold;
        document.educate = Some(child.encode_to_vec());
        Ok(())
    })?;
    let result = store_result(result);
    Some(Sc27007 {
        result,
        drops: Vec::new(),
    })
}

pub fn trigger_end(ctx: &Ctx<'_>, commander: Commander, request: Cs27008) -> Option<Sc27009> {
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        let mut child = child_mut(document)?;
        let qualified = request
            .qualified_id
            .iter()
            .copied()
            .collect::<BTreeSet<_>>();
        if child.is_ending != 0
            || request.ending_id == 0
            || !qualified.contains(&request.ending_id)
            || qualified.len() != request.qualified_id.len()
            || !time_reached(&child.cur_time, &ENDING_TIME)
        {
            return Err(INVALID);
        }
        child.is_ending = 1;
        child.realized_wish.extend(qualified);
        child.realized_wish.sort_unstable();
        child.realized_wish.dedup();
        document.educate = Some(child.encode_to_vec());
        Ok(())
    })?;
    Some(Sc27009 {
        result: store_result(result),
    })
}

fn child_mut(
    document: &mut crate::player::document::PlayerDocument,
) -> Result<crate::proto::ChildInfo, u32> {
    let child = document.educate.as_deref().ok_or(INVALID)?;
    let child = crate::proto::ChildInfo::decode(child).map_err(|_| INVALID)?;
    if !crate::operations::challenge_requests::valid_educate_state(&child.encode_to_vec()) {
        return Err(INVALID);
    }
    document.educate = Some(child.encode_to_vec());
    Ok(child)
}

fn apply_drop(child: &mut crate::proto::ChildInfo, drop: &ChildDrop) {
    match drop.r#type {
        DROP_ATTR => {
            if let Some(attr) = child.attrs.iter_mut().find(|attr| attr.id == drop.id) {
                attr.val = attr.val.saturating_add_signed(drop.number);
            }
        }
        DROP_RESOURCE => match drop.id {
            RES_MONEY => {
                child.money = child
                    .money
                    .saturating_add_signed(drop.number)
                    .min(MAX_RESOURCE)
            }
            RES_MOOD => child.mood = child.mood.saturating_add_signed(drop.number).min(100),
            RES_SITE => child.site_number = child.site_number.saturating_add_signed(drop.number),
            RES_FAVOR => child.favor.exp = child.favor.exp.saturating_add_signed(drop.number),
            _ => {}
        },
        _ => {}
    }
}

fn next_week(time: &ChildTime) -> ChildTime {
    if time.week >= 4 {
        ChildTime {
            month: time.month.saturating_add(1),
            week: 1,
            day: 1,
        }
    } else {
        ChildTime {
            month: time.month,
            week: time.week + 1,
            day: 1,
        }
    }
}

fn time_reached(current: &ChildTime, target: &ChildTime) -> bool {
    (current.month, current.week, current.day) >= (target.month, target.week, target.day)
}

fn store_result(result: Result<(), StoreError<u32>>) -> u32 {
    match result {
        Ok(()) => 0,
        Err(StoreError::Rejected(code)) => code,
        Err(StoreError::Persist(_)) => INVALID,
    }
}
