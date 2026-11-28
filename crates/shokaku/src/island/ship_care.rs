use crate::island::config::IslandConfig;
use crate::proto::{
    Cs21605, Cs21607, Cs21611, Cs21613, PbIslandBuff, PbIslandItem, PbIslandShip, PbShipAttr,
    Sc21201, Sc21606, Sc21608, Sc21612, Sc21614,
};
use prost::Message;
use serde_json::Value;

pub struct Attr;
pub struct Exp;
pub struct Skill;
pub struct Gift;
macro_rules! packet {
    ($name:ident, $req:ty, $res:ty, $id:expr) => {
        impl crate::packet::Packet for $name {
            const REQUEST: u16 = $id;
            const RESPONSE: u16 = $id + 1;
            type Request = $req;
            type Response = $res;
        }
    };
}
packet!(Attr, Cs21605, Sc21606, 21605);
packet!(Exp, Cs21607, Sc21608, 21607);
packet!(Skill, Cs21611, Sc21612, 21611);
packet!(Gift, Cs21613, Sc21614, 21613);

fn entries(value: &Value) -> Vec<Value> {
    crate::player::gamedata::value_entries_from(value.clone()).unwrap_or_default()
}
fn number(value: &Value) -> u32 {
    value
        .as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .or_else(|| value.as_str().and_then(|s| s.parse().ok()))
        .unwrap_or(0)
}
fn take(snapshot: &mut Sc21201, costs: &[PbIslandItem]) -> Option<()> {
    let items = &mut snapshot.island.private_data.as_mut()?.item_list;
    for cost in costs {
        if cost.num == 0 {
            return None;
        }
        let item = items.iter_mut().find(|i| i.id == cost.id)?;
        item.num = item.num.checked_sub(cost.num)?;
    }
    Some(())
}
fn ship_index(snapshot: &Sc21201, id: u32) -> Option<usize> {
    snapshot
        .island
        .public_data
        .ship_sys
        .ship_list
        .iter()
        .position(|s| s.id == id)
}
fn upgrade_attr(snapshot: &mut Sc21201, config: &IslandConfig, req: &Cs21605) -> Option<()> {
    let index = ship_index(snapshot, req.ship_id)?;
    let template = config.characters.get(&req.ship_id)?;
    let allowed = entries(&template.att_item)
        .get(usize::try_from(req.r#type.checked_sub(1)?).ok()?)
        .map(entries)?;
    let ship = &snapshot.island.public_data.ship_sys.ship_list[index];
    let limit = entries(&template.extra_max)
        .into_iter()
        .map(|v| entries(&v))
        .find(|v| v.first().is_some_and(|id| number(id) == req.r#type))?;
    let caps = entries(limit.get(1)?);
    let cap = number(caps.get(usize::from(ship.up_limit_state != 0))?);
    let old = ship
        .extra_attr_list
        .iter()
        .find(|v| v.id == req.r#type)
        .map_or(0, |v| v.value);
    if old >= cap || req.item_list.is_empty() {
        return None;
    }
    let mut added: u32 = 0;
    for item in &req.item_list {
        if !allowed.iter().any(|id| number(id) == item.id) {
            return None;
        }
        added = added.saturating_add(
            number(&config.items.get(&item.id)?.usage_arg).saturating_mul(item.num),
        );
    }
    take(snapshot, &req.item_list)?;
    let ship = &mut snapshot.island.public_data.ship_sys.ship_list[index];
    if let Some(attr) = ship.extra_attr_list.iter_mut().find(|v| v.id == req.r#type) {
        attr.value = old.saturating_add(added).min(cap);
    } else {
        ship.extra_attr_list.push(PbShipAttr {
            id: req.r#type,
            value: added.min(cap),
        });
    }
    Some(())
}
fn add_exp(snapshot: &mut Sc21201, config: &IslandConfig, req: &Cs21607) -> Option<u32> {
    let index = ship_index(snapshot, req.ship_id)?;
    let template = config.characters.get(&req.ship_id)?;
    let ship = &snapshot.island.public_data.ship_sys.ship_list[index];
    let max = ship.break_lv.saturating_mul(template.upgrade_level[0]);
    if ship.lv >= max || req.item_list.is_empty() {
        return None;
    }
    let mut exp: u32 = 0;
    for item in &req.item_list {
        let book = config.items.get(&item.id)?;
        if book.r#type != 5 {
            return None;
        }
        exp = exp.saturating_add(number(&book.usage_arg).saturating_mul(item.num));
    }
    take(snapshot, &req.item_list)?;
    grant_exp(
        &mut snapshot.island.public_data.ship_sys.ship_list[index],
        config,
        exp,
    )?;
    Some(exp)
}

pub(crate) fn grant_exp(ship: &mut PbIslandShip, config: &IslandConfig, exp: u32) -> Option<()> {
    if exp == 0 {
        return Some(());
    }
    let max = ship
        .break_lv
        .saturating_mul(config.characters.get(&ship.id)?.upgrade_level[0]);
    ship.exp = ship.exp.saturating_add(exp);
    while ship.lv < max {
        let needed = config.chara_levels.get(&ship.lv)?.level_up_exp;
        if needed == 0 || ship.exp < needed {
            break;
        }
        ship.exp -= needed;
        ship.lv += 1;
    }
    if ship.lv >= max {
        ship.exp = 0;
    }
    Some(())
}
fn upgrade_skill(snapshot: &mut Sc21201, config: &IslandConfig, id: u32) -> Option<()> {
    let index = ship_index(snapshot, id)?;
    let template = config.characters.get(&id)?;
    let ship = &snapshot.island.public_data.ship_sys.ship_list[index];
    let skill = config.chara_skills.get(&template.skill_id)?;
    let level = ship.skill_lv.max(1);
    if ship.break_lv < template.skill_unlock
        || usize::try_from(level).ok()? >= skill.skill_effect.len()
    {
        return None;
    }
    let costs: Vec<_> = skill
        .material
        .get(usize::try_from(level - 1).ok()?)?
        .iter()
        .map(|[id, num]| PbIslandItem { id: *id, num: *num })
        .collect();
    take(snapshot, &costs)?;
    snapshot.island.public_data.ship_sys.ship_list[index].skill_lv = level + 1;
    let effects = entries(skill.skill_effect.get(level as usize)?);
    let global = &mut snapshot
        .island
        .private_data
        .as_mut()?
        .global_buff
        .forever_list;
    global.retain(|ship_id| *ship_id != id);
    if effects.iter().any(|effect| {
        config
            .buffs
            .get(&number(effect))
            .is_some_and(|buff| matches!(buff.buff_type, 603 | 604))
    }) {
        global.push(id);
    }
    Some(())
}
fn give(snapshot: &mut Sc21201, config: &IslandConfig, id: u32, gift: u32, now: u32) -> Option<()> {
    let index = ship_index(snapshot, id)?;
    let template = config.characters.get(&id)?;
    let item = config.items.get(&gift)?;
    if item.usage != "usage_island_gift" {
        return None;
    }
    let value = if let Some(s) = item.usage_arg.as_str() {
        serde_json::from_str(s).ok()?
    } else {
        item.usage_arg.clone()
    };
    let args = entries(&value);
    let effect = entries(args.get(usize::from(template.gift_id.contains(&gift)))?);
    let energy = number(effect.first()?);
    let buffs = entries(effect.get(1)?);
    take(snapshot, &[PbIslandItem { id: gift, num: 1 }])?;
    let ship = &mut snapshot.island.public_data.ship_sys.ship_list[index];
    let max = template.power.saturating_add(
        template
            .upgrade_power
            .iter()
            .take(ship.break_lv as usize)
            .sum::<u32>(),
    );
    ship.power = ship.power.saturating_add(energy).min(max);
    for buff in buffs {
        let id = number(&buff);
        ship.buff_list.retain(|b| b.id != id);
        if let Some(new_buff) = config.buffs.get(&id) {
            if let Some(pos) = ship.buff_list.iter().position(|existing| {
                config.buffs.get(&existing.id).is_some_and(|old| {
                    (old.buff_time == 0 || existing.start_time.saturating_add(old.buff_time) > now)
                        && new_buff.type_duel.contains(&old.buff_group)
                })
            }) {
                ship.buff_list.remove(pos);
            }
            if let Some(pos) = ship
                .buff_list
                .iter()
                .position(|existing| new_buff.buff_duel.contains(&existing.id))
            {
                ship.buff_list.remove(pos);
            }
        }
        ship.buff_list.push(PbIslandBuff {
            id,
            start_time: now,
        });
    }
    Some(())
}
fn update<T>(
    ctx: &crate::network::router::Ctx<'_>,
    commander: u32,
    action: impl FnOnce(&mut Sc21201, &IslandConfig) -> Option<T>,
) -> Option<T> {
    let config = &ctx.gamedata?.island;
    ctx.player_state?
        .write(Some(commander), |doc| {
            let mut snapshot = match &doc.island {
                Some(saved) => Sc21201::decode(saved.snapshot.as_slice()).map_err(|_| ())?,
                None => crate::island::snapshot::initial(commander, ctx.gamedata),
            };
            let result = action(&mut snapshot, config).ok_or(())?;
            let saved = crate::island::snapshot::IslandState {
                snapshot: snapshot.encode_to_vec(),
            };
            if !saved.valid(commander) {
                return Err(());
            }
            doc.island = Some(saved);
            Ok(result)
        })?
        .ok()
}
pub fn attr(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    req: Cs21605,
) -> Option<Sc21606> {
    Some(Sc21606 {
        result: u32::from(update(ctx, commander.0, |s, c| upgrade_attr(s, c, &req)).is_none()),
    })
}
pub fn exp(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    req: Cs21607,
) -> Option<Sc21608> {
    let result = update(ctx, commander.0, |s, c| add_exp(s, c, &req));
    Some(Sc21608 {
        result: u32::from(result.is_none()),
        add_exp: result.unwrap_or(0),
    })
}
pub fn skill(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    req: Cs21611,
) -> Option<Sc21612> {
    Some(Sc21612 {
        result: u32::from(
            update(ctx, commander.0, |s, c| upgrade_skill(s, c, req.ship_id)).is_none(),
        ),
    })
}
pub fn gift(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    req: Cs21613,
) -> Option<Sc21614> {
    Some(Sc21614 {
        result: u32::from(
            update(ctx, commander.0, |s, c| {
                give(s, c, req.ship_id, req.gift_id, ctx.clock.unix_seconds())
            })
            .is_none(),
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proto::PbIslandShip;

    #[test]
    fn island_ship_care_growth_and_gift() {
        let path = std::env::temp_dir().join(format!("island-care-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(path.join("island_chara_template.json"), r#"{"7":{"power":100,"upgrade_level":[2,4],"upgrade_material":[],"upgrade_power":[0],"att_item":[[11]],"extra_max":[[1,[10,20]]],"skill_id":1,"skill_unlock":1,"gift_id":[13]}}"#).unwrap();
        std::fs::write(path.join("island_item_data_template.json"), r#"{"11":{"type":1,"group_max":0,"rarity":1,"usage_arg":"4"},"12":{"type":5,"group_max":0,"rarity":1,"usage_arg":"100"},"13":{"type":1,"group_max":0,"rarity":1,"usage":"usage_island_gift","usage_arg":[[10,[]],[30,[9]]]},"14":{"type":1,"group_max":0,"rarity":1}}"#).unwrap();
        std::fs::write(
            path.join("island_chara_level.json"),
            r#"{"1":{"level_up_exp":100}}"#,
        )
        .unwrap();
        std::fs::write(
            path.join("island_chara_skill.json"),
            r#"{"1":{"material":[[[14,2]]],"skill_effect":[[1],[2]]}}"#,
        )
        .unwrap();
        let config = IslandConfig::load(&path).unwrap();
        let mut snapshot = crate::island::snapshot::initial(1, None);
        snapshot
            .island
            .public_data
            .ship_sys
            .ship_list
            .push(PbIslandShip {
                id: 7,
                lv: 1,
                break_lv: 1,
                skill_lv: 1,
                power: 50,
                ..Default::default()
            });
        snapshot.island.private_data.as_mut().unwrap().item_list = vec![
            PbIslandItem { id: 11, num: 3 },
            PbIslandItem { id: 12, num: 1 },
            PbIslandItem { id: 13, num: 1 },
            PbIslandItem { id: 14, num: 2 },
        ];
        upgrade_attr(
            &mut snapshot,
            &config,
            &Cs21605 {
                ship_id: 7,
                r#type: 1,
                item_list: vec![PbIslandItem { id: 11, num: 3 }],
            },
        )
        .unwrap();
        assert_eq!(
            snapshot.island.public_data.ship_sys.ship_list[0].extra_attr_list[0].value,
            10
        );
        assert_eq!(
            add_exp(
                &mut snapshot,
                &config,
                &Cs21607 {
                    ship_id: 7,
                    item_list: vec![PbIslandItem { id: 12, num: 1 }]
                }
            ),
            Some(100)
        );
        upgrade_skill(&mut snapshot, &config, 7).unwrap();
        give(&mut snapshot, &config, 7, 13, 123).unwrap();
        let ship = &snapshot.island.public_data.ship_sys.ship_list[0];
        assert_eq!(
            (ship.lv, ship.exp, ship.skill_lv, ship.power),
            (2, 0, 2, 80)
        );
        assert_eq!(
            (ship.buff_list[0].id, ship.buff_list[0].start_time),
            (9, 123)
        );
        assert!(
            snapshot
                .island
                .private_data
                .as_ref()
                .unwrap()
                .item_list
                .iter()
                .all(|item| item.num == 0)
        );
        std::fs::remove_dir_all(path).unwrap();
    }
}
