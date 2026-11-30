use crate::proto::{Cs21601, Cs21603, Cs21609, PbIslandShip, Sc21201, Sc21602, Sc21604, Sc21610};
use prost::Message;

const LIMIT_UNLOCK_ITEM: u32 = 100101;

pub struct Invite;
pub struct Breakout;
pub struct Unlock;

macro_rules! packet {
    ($name:ident, $req:ty, $res:ty, $request:expr, $response:expr) => {
        impl crate::packet::Packet for $name {
            const REQUEST: u16 = $request;
            const RESPONSE: u16 = $response;
            type Request = $req;
            type Response = $res;
        }
    };
}
packet!(Invite, Cs21609, Sc21610, 21609, 21610);
packet!(Breakout, Cs21601, Sc21602, 21601, 21602);
packet!(Unlock, Cs21603, Sc21604, 21603, 21604);

fn invite_ship(
    snapshot: &mut Sc21201,
    config: &crate::island::config::IslandConfig,
    id: u32,
) -> Option<PbIslandShip> {
    let template = config.characters.get(&id)?;
    let ships = &mut snapshot.island.public_data.ship_sys;
    let index = ships.invite_list.iter().position(|item| *item == id)?;
    if ships.ship_list.iter().any(|ship| ship.id == id) || id == 0 || template.upgrade_level[0] == 0
    {
        return None;
    }
    let power = template
        .power
        .checked_add(template.upgrade_power.first().copied().unwrap_or(0))?;
    let ship = PbIslandShip {
        id,
        lv: 1,
        break_lv: 1,
        skill_lv: 1,
        power,
        ..Default::default()
    };
    ships.invite_list.remove(index);
    ships.ship_list.push(ship.clone());
    Some(ship)
}

fn breakout_ship(
    snapshot: &mut Sc21201,
    config: &crate::island::config::IslandConfig,
    id: u32,
) -> Option<()> {
    let template = config.characters.get(&id)?;
    let ship = snapshot
        .island
        .public_data
        .ship_sys
        .ship_list
        .iter_mut()
        .find(|ship| ship.id == id)?;
    let phase = template.upgrade_level[0];
    if phase == 0
        || ship.break_lv == 0
        || ship.break_lv > template.upgrade_level[1]
        || ship.lv % phase != 0
    {
        return None;
    }
    let costs = template
        .upgrade_material
        .get(usize::try_from(ship.break_lv - 1).ok()?)?;
    let items = &mut snapshot.island.private_data.as_mut()?.item_list;
    for [id, count] in costs {
        let item = items.iter_mut().find(|item| item.id == *id)?;
        item.num = item.num.checked_sub(*count)?;
    }
    let increase = template
        .upgrade_power
        .get(usize::try_from(ship.break_lv).ok()?)
        .copied()
        .unwrap_or(0);
    ship.power = ship.power.checked_add(increase)?;
    ship.break_lv = ship.break_lv.checked_add(1)?;
    Some(())
}

fn unlock_ship(snapshot: &mut Sc21201, id: u32) -> Option<()> {
    let ship = snapshot
        .island
        .public_data
        .ship_sys
        .ship_list
        .iter_mut()
        .find(|ship| ship.id == id)?;
    if ship.up_limit_state != 0 {
        return None;
    }
    let item = snapshot
        .island
        .private_data
        .as_mut()?
        .item_list
        .iter_mut()
        .find(|item| item.id == LIMIT_UNLOCK_ITEM)?;
    item.num = item.num.checked_sub(1)?;
    ship.up_limit_state = 1;
    Some(())
}

fn update<T>(
    ctx: &crate::network::router::Ctx<'_>,
    commander: u32,
    action: impl FnOnce(&mut Sc21201) -> Option<T>,
) -> Option<T> {
    ctx.player_state?
        .write(Some(commander), |doc| {
            let mut snapshot = match &doc.island {
                Some(saved) => Sc21201::decode(saved.snapshot.as_slice()).map_err(|_| ())?,
                None => crate::island::snapshot::initial(commander, ctx.gamedata),
            };
            let result = action(&mut snapshot).ok_or(())?;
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

pub fn invite(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    req: Cs21609,
) -> Option<Sc21610> {
    let ship = ctx.gamedata.and_then(|config| {
        update(ctx, commander.0, |snapshot| {
            invite_ship(snapshot, &config.island, req.ship_id)
        })
    });
    Some(match ship {
        Some(ship) => Sc21610 { result: 0, ship },
        None => Sc21610 {
            result: 1,
            ship: PbIslandShip::default(),
        },
    })
}
pub fn breakout(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    req: Cs21601,
) -> Option<Sc21602> {
    let success = ctx
        .gamedata
        .and_then(|config| {
            update(ctx, commander.0, |snapshot| {
                breakout_ship(snapshot, &config.island, req.ship_id)
            })
        })
        .is_some();
    Some(Sc21602 {
        result: u32::from(!success),
    })
}
pub fn unlock(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    req: Cs21603,
) -> Option<Sc21604> {
    let success = update(ctx, commander.0, |snapshot| {
        unlock_ship(snapshot, req.ship_id)
    })
    .is_some();
    Some(Sc21604 {
        result: u32::from(!success),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proto::PbIslandItem;

    #[test]
    fn island_ship_invite_breakout_and_unlock() {
        let path = std::env::temp_dir().join(format!("island-ship-growth-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(path.join("island_chara_template.json"), r#"{"10703":{"power":100,"upgrade_level":[10,4],"upgrade_material":[[[7,2]],[[7,3]]],"upgrade_power":[0,10,10]}}"#).unwrap();
        let config = crate::island::config::IslandConfig::load(&path).unwrap();
        let mut snapshot = crate::island::snapshot::initial(1, None);
        snapshot.island.public_data.ship_sys.invite_list.push(10703);
        assert_eq!(
            invite_ship(&mut snapshot, &config, 10703).unwrap().power,
            100
        );
        assert!(invite_ship(&mut snapshot, &config, 10703).is_none());
        assert!(breakout_ship(&mut snapshot, &config, 10703).is_none());
        snapshot.island.public_data.ship_sys.ship_list[0].lv = 10;
        let items = &mut snapshot.island.private_data.as_mut().unwrap().item_list;
        items.push(PbIslandItem { id: 7, num: 2 });
        items.push(PbIslandItem {
            id: LIMIT_UNLOCK_ITEM,
            num: 1,
        });
        assert!(breakout_ship(&mut snapshot, &config, 10703).is_some());
        let ship = &snapshot.island.public_data.ship_sys.ship_list[0];
        assert_eq!((ship.break_lv, ship.power), (2, 110));
        assert_eq!(
            snapshot.island.private_data.as_ref().unwrap().item_list[0].num,
            0
        );
        assert!(unlock_ship(&mut snapshot, 10703).is_some());
        assert!(unlock_ship(&mut snapshot, 10703).is_none());
        assert_eq!(
            snapshot.island.public_data.ship_sys.ship_list[0].up_limit_state,
            1
        );
        assert_eq!(
            snapshot.island.private_data.as_ref().unwrap().item_list[1].num,
            0
        );
        std::fs::remove_dir_all(path).unwrap();
    }
}
