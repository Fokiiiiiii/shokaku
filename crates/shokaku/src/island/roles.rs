use crate::proto::{Cs21621, Cs21624, Cs21630, Sc21201, Sc21622, Sc21625, Sc21631};
use prost::Message;
use std::collections::BTreeSet;

pub struct CommanderRead;
pub struct RoleRead;
pub struct Follower;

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
packet!(CommanderRead, Cs21621, Sc21622, 21621, 21622);
packet!(RoleRead, Cs21624, Sc21625, 21624, 21625);
packet!(Follower, Cs21630, Sc21631, 21630, 21631);

fn read_dresses(snapshot: &mut Sc21201, ids: &[u32], commander: bool) -> Option<()> {
    if ids.iter().copied().collect::<BTreeSet<_>>().len() != ids.len() {
        return None;
    }
    if commander {
        let dresses = &mut snapshot.island.private_data.as_mut()?.user_dress.had_dress;
        if ids
            .iter()
            .any(|id| !dresses.iter().any(|dress| dress.id == *id))
        {
            return None;
        }
        for dress in dresses.iter_mut().filter(|dress| ids.contains(&dress.id)) {
            dress.state = 1;
        }
    } else {
        let dresses = &mut snapshot.island.public_data.ship_sys.had_dress;
        if ids
            .iter()
            .any(|id| !dresses.iter().any(|dress| dress.id == *id))
        {
            return None;
        }
        for dress in dresses.iter_mut().filter(|dress| ids.contains(&dress.id)) {
            dress.read = 1;
        }
    }
    Some(())
}

fn follow(
    snapshot: &mut Sc21201,
    config: &crate::island::config::IslandConfig,
    id: u32,
    op: u32,
    now: u32,
) -> Option<()> {
    let ship = snapshot
        .island
        .public_data
        .ship_sys
        .ship_list
        .iter()
        .find(|ship| ship.id == id);
    if ship.is_none() && id != 1 {
        return None;
    }
    let followers = &mut snapshot.island.private_data.as_mut()?.follow_ships;
    match op {
        1 => {
            let template = config.characters.get(&id)?;
            let tasks = &snapshot.island.public_data.task_info;
            if followers.contains(&id)
                || followers.len() >= usize::try_from(config.number("max_follower_cnt")?).ok()?
                || ship.is_some_and(|ship| ship.recover_time > now && ship.work_place.r#type != 0)
                || template
                    .in_task
                    .iter()
                    .any(|id| tasks.task_list.iter().any(|task| task.id == *id))
            {
                return None;
            }
            followers.push(id);
        }
        2 => {
            let index = followers.iter().position(|follower| *follower == id)?;
            followers.remove(index);
        }
        _ => return None,
    }
    Some(())
}

fn update(
    ctx: &crate::network::router::Ctx<'_>,
    commander: u32,
    action: impl FnOnce(&mut Sc21201) -> Option<()>,
) -> bool {
    ctx.player_state
        .and_then(|state| {
            state.write(Some(commander), |doc| {
                let mut snapshot = match &doc.island {
                    Some(saved) => Sc21201::decode(saved.snapshot.as_slice()).map_err(|_| ())?,
                    None => crate::island::snapshot::initial(commander, ctx.gamedata),
                };
                action(&mut snapshot).ok_or(())?;
                let saved = crate::island::snapshot::IslandState {
                    snapshot: snapshot.encode_to_vec(),
                };
                if !saved.valid(commander) {
                    return Err(());
                }
                doc.island = Some(saved);
                Ok(())
            })
        })
        .is_some_and(|result| result.is_ok())
}

pub fn commander_read(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    req: Cs21621,
) -> Option<Sc21622> {
    Some(Sc21622 {
        result: u32::from(!update(ctx, commander.0, |snapshot| {
            read_dresses(snapshot, &req.dress_id, true)
        })),
    })
}
pub fn role_read(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    req: Cs21624,
) -> Option<Sc21625> {
    Some(Sc21625 {
        result: u32::from(!update(ctx, commander.0, |snapshot| {
            read_dresses(snapshot, &req.dress_id, false)
        })),
    })
}
pub fn follower(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    req: Cs21630,
) -> Option<Sc21631> {
    let success = ctx.gamedata.is_some_and(|data| {
        update(ctx, commander.0, |snapshot| {
            follow(
                snapshot,
                &data.island,
                req.ship_id,
                req.r#type,
                ctx.clock.unix_seconds(),
            )
        })
    });
    Some(Sc21631 {
        result: u32::from(!success),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proto::{PbIslandShip, PbTask};

    #[test]
    fn follower_checks_capacity_tasks_and_work() {
        let path = std::env::temp_dir().join(format!("island-follow-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(
            path.join("island_set.json"),
            r#"{"max_follower_cnt":{"key_value_int":1,"key_value_varchar":""}}"#,
        )
        .unwrap();
        std::fs::write(path.join("island_chara_template.json"), r#"{"7":{"power":100,"upgrade_level":[10,4],"upgrade_material":[],"upgrade_power":[],"in_task":[42]}}"#).unwrap();
        let config = crate::island::config::IslandConfig::load(&path).unwrap();
        let mut snapshot = crate::island::snapshot::initial(1, None);
        snapshot
            .island
            .public_data
            .ship_sys
            .ship_list
            .push(PbIslandShip {
                id: 7,
                ..Default::default()
            });
        snapshot
            .island
            .public_data
            .task_info
            .task_list
            .push(PbTask {
                id: 42,
                ..Default::default()
            });
        assert!(follow(&mut snapshot, &config, 7, 1, 10).is_none());
        snapshot.island.public_data.task_info.task_list.clear();
        let ship = &mut snapshot.island.public_data.ship_sys.ship_list[0];
        ship.work_place.r#type = 1;
        ship.recover_time = 20;
        assert!(follow(&mut snapshot, &config, 7, 1, 10).is_none());
        assert!(follow(&mut snapshot, &config, 7, 1, 20).is_some());
        assert!(follow(&mut snapshot, &config, 7, 1, 20).is_none());
        assert!(follow(&mut snapshot, &config, 7, 2, 20).is_some());
        assert!(follow(&mut snapshot, &config, 7, 2, 20).is_none());
        std::fs::remove_dir_all(path).unwrap();
    }
}
