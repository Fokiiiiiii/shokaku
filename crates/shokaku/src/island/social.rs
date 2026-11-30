use crate::network::router::{Commander, Ctx, Reply};
use crate::proto::*;
use prost::Message;

const LIST_LIMIT: usize = 100;
const AGORA_COST_ITEM: u32 = 2001;
const AGORA_COST: u32 = 5;
const AGORA_MAX_LEVEL: u32 = 3;
const GIFT_COUNT: u32 = 6;
const GIFT_ITEM: u32 = 4;
const DAY: u32 = 86400;

macro_rules! packet {
    ($name:ident, $req:ty, $resp:ty, $id:expr) => {
        pub struct $name;
        impl crate::packet::Packet for $name {
            const REQUEST: u16 = $id;
            const RESPONSE: u16 = $id + 1;
            type Request = $req;
            type Response = $resp;
        }
    };
}
packet!(Access, Cs21302, Sc21303, 21302);
packet!(Upgrade, Cs21305, Sc21306, 21305);
packet!(Placement, Cs21307, Sc21308, 21307);
packet!(SignIn, Cs21310, Sc21311, 21310);

fn transaction<T>(
    ctx: &Ctx<'_>,
    commander: Commander,
    f: impl FnOnce(&mut Sc21201, u32, &str) -> Option<T>,
) -> Option<Result<T, crate::player::store::StoreError<()>>> {
    ctx.player_state?.write(Some(commander.0), |doc| {
        let mut snapshot = match &doc.island {
            Some(saved) => Sc21201::decode(saved.snapshot.as_slice()).map_err(|_| ())?,
            None => crate::island::snapshot::initial(commander.0, ctx.gamedata),
        };
        let result = f(&mut snapshot, ctx.clock.unix_seconds(), &doc.region).ok_or(())?;
        let saved = crate::island::snapshot::IslandState {
            snapshot: snapshot.encode_to_vec(),
        };
        if !saved.valid(commander.0) {
            return Err(());
        }
        doc.island = Some(saved);
        Ok(result)
    })
}

pub(crate) fn refresh(s: &mut Sc21201, now: u32) {
    let public = &mut s.island.public_data;
    if public.tree_gift_timestamp != 0 && public.tree_gift_timestamp <= now {
        public.tree_gift_timestamp = 0;
        public.tree_gift_count = 0;
        public.tree_gift_visitor.clear();
        public.tree_gift_invited.clear();
        if let Some(private) = &mut s.island.private_data {
            private
                .daily_list
                .retain(|entry| entry.key != 1 && entry.key != 3);
        }
    }
}

fn access(s: &mut Sc21201, req: Cs21302) -> Option<()> {
    let private = s.island.private_data.as_mut()?;
    match req.cmd {
        1 if req.user_id_list.len() <= LIST_LIMIT => private.white_list = req.user_id_list,
        2 if req.user_id_list.len() <= LIST_LIMIT => private.black_list = req.user_id_list,
        3 => (),
        4 => {
            for id in req.user_id_list {
                if !private.black_list.contains(&id) {
                    private.black_list.push(id);
                }
            }
            if private.black_list.len() > LIST_LIMIT {
                return None;
            }
        }
        _ => return None,
    }
    Some(())
}

fn upgrade(s: &mut Sc21201, req: Cs21305) -> Option<()> {
    if req.r#type != 0 || s.island.public_data.agora_level >= AGORA_MAX_LEVEL {
        return None;
    }
    let items = &mut s.island.private_data.as_mut()?.item_list;
    let item = items
        .iter_mut()
        .find(|i| i.id == AGORA_COST_ITEM && i.num >= AGORA_COST)?;
    item.num -= AGORA_COST;
    s.island.public_data.agora_level += 1;
    Some(())
}

fn next_midnight(now: u32, region: &str) -> u32 {
    let anchor = match region {
        "CN" | "TW" => 16 * 3600,
        "EN" => 7 * 3600,
        _ => 15 * 3600,
    };
    ((u64::from(now) + u64::from(DAY) - anchor) / u64::from(DAY) * u64::from(DAY) + anchor)
        .try_into()
        .unwrap_or(u32::MAX)
}

fn sign_in(
    s: &mut Sc21201,
    req: Cs21310,
    now: u32,
    region: &str,
) -> Option<(Vec<Dropinfo>, Sc21314)> {
    let public = &mut s.island.public_data;
    let private = s.island.private_data.as_mut()?;
    if req.island_id == 0 && req.pos == 0 {
        if public.tree_gift_timestamp > now {
            return None;
        }
        private
            .daily_list
            .retain(|entry| entry.key != 1 && entry.key != 3);
        private.daily_list.push(Kvdata { key: 3, value: 1 });
        public.tree_gift_count = GIFT_COUNT;
        public.tree_gift_visitor = vec![0; GIFT_COUNT as usize];
        public.tree_gift_invited.clear();
        public.tree_gift_timestamp = next_midnight(now, region);
    } else {
        if req.island_id != public.id
            || req.pos == 0
            || public.tree_gift_timestamp <= now
            || private.daily_list.iter().any(|e| e.key == 1 && e.value > 0)
        {
            return None;
        }
        let visitor = public.tree_gift_visitor.get_mut((req.pos - 1) as usize)?;
        if *visitor != 0 || public.tree_gift_count == 0 {
            return None;
        }
        *visitor = public.id;
        public.tree_gift_count -= 1;
        private.daily_list.push(Kvdata { key: 1, value: 1 });
        if let Some(item) = private.item_list.iter_mut().find(|i| i.id == GIFT_ITEM) {
            item.num += 1;
        } else {
            private.item_list.push(PbIslandItem {
                id: GIFT_ITEM,
                num: 1,
            });
        }
    }
    let drops = if req.pos == 0 {
        vec![]
    } else {
        vec![Dropinfo {
            r#type: 41,
            id: GIFT_ITEM,
            number: 1,
        }]
    };
    Some((
        drops,
        Sc21314 {
            island_id: public.id,
            gift_count: public.tree_gift_count,
            gift_visitor: public.tree_gift_visitor.clone(),
            gift_timestamp: public.tree_gift_timestamp,
            cmd: 1,
        },
    ))
}

fn visit_peer_island(
    visitor_document: &mut crate::player::document::PlayerDocument,
    host_document: &mut crate::player::document::PlayerDocument,
    request: Cs21310,
    now: u32,
    gamedata: Option<&crate::player::gamedata::GameData>,
) -> Option<(Vec<Dropinfo>, Sc21314)> {
    let visitor_id = visitor_document.commander_id;
    let mut visitor = visitor_document
        .island
        .as_ref()
        .and_then(|saved| Sc21201::decode(saved.snapshot.as_slice()).ok())
        .unwrap_or_else(|| crate::island::snapshot::initial(visitor_id, gamedata));
    let mut host = Sc21201::decode(host_document.island.as_ref()?.snapshot.as_slice()).ok()?;
    crate::island::social::refresh(&mut visitor, now);
    crate::island::social::refresh(&mut host, now);

    let host_public = &mut host.island.public_data;
    if host_public.id != request.island_id
        || (!host_public.flag_list.contains(&5)
            && !host_public.tree_gift_invited.contains(&visitor_id))
        || host_public.tree_gift_timestamp <= now
    {
        return None;
    }
    let private = visitor.island.private_data.as_mut()?;
    if private
        .daily_list
        .iter()
        .any(|entry| entry.key == 1 && entry.value > 0)
    {
        return None;
    }
    let slot_index = usize::try_from(request.pos.checked_sub(1)?).ok()?;
    let visitor_slot = host_public.tree_gift_visitor.get_mut(slot_index)?;
    if *visitor_slot != 0 || host_public.tree_gift_count == 0 {
        return None;
    }
    let item = private
        .item_list
        .iter_mut()
        .find(|item| item.id == GIFT_ITEM);
    if let Some(item) = item {
        item.num = item.num.checked_add(1)?;
    } else {
        private.item_list.push(PbIslandItem {
            id: GIFT_ITEM,
            num: 1,
        });
    }
    private.daily_list.push(Kvdata { key: 1, value: 1 });
    *visitor_slot = visitor_id;
    host_public.tree_gift_count -= 1;
    let update = Sc21314 {
        island_id: host_public.id,
        gift_count: host_public.tree_gift_count,
        gift_visitor: host_public.tree_gift_visitor.clone(),
        gift_timestamp: host_public.tree_gift_timestamp,
        cmd: 1,
    };

    let visitor_state = crate::island::snapshot::IslandState {
        snapshot: visitor.encode_to_vec(),
    };
    let host_state = crate::island::snapshot::IslandState {
        snapshot: host.encode_to_vec(),
    };
    if !visitor_state.valid(visitor_id) || !host_state.valid(request.island_id) {
        return None;
    }
    visitor_document.island = Some(visitor_state);
    host_document.island = Some(host_state);
    Some((
        vec![Dropinfo {
            r#type: 41,
            id: GIFT_ITEM,
            number: 1,
        }],
        update,
    ))
}

pub fn access_route(ctx: &Ctx<'_>, commander: Commander, req: Cs21302) -> Option<Sc21303> {
    let result = transaction(ctx, commander, |s, _, _| access(s, req))?;
    Some(Sc21303 {
        result: u32::from(result.is_err()),
    })
}
pub fn upgrade_route(ctx: &Ctx<'_>, commander: Commander, req: Cs21305) -> Option<Sc21306> {
    let result = transaction(ctx, commander, |s, _, _| upgrade(s, req))?;
    Some(Sc21306 {
        result: u32::from(result.is_err()),
    })
}
pub fn placement_route(ctx: &Ctx<'_>, commander: Commander, req: Cs21307) -> Option<Sc21308> {
    let result = transaction(ctx, commander, |s, _, _| {
        s.island.public_data.placed_data = req.update_data;
        Some(())
    })?;
    Some(Sc21308 {
        result: u32::from(result.is_err()),
    })
}
fn sign_in_tasks(
    s: &mut Sc21201,
    config: Option<&crate::island::config::IslandConfig>,
) -> Vec<PbTask> {
    let Some(config) = config else {
        return vec![];
    };
    let mut changed = Vec::new();
    for task in &mut s.island.public_data.task_info.task_list {
        let Some(definition) = config.tasks.get(&task.id) else {
            continue;
        };
        let mut updated = false;
        for id in &definition.target_id {
            let Some(target) = config.targets.get(id) else {
                continue;
            };
            if target.r#type != 13 || !target.target_param.is_empty() {
                continue;
            }
            if let Some(process) = task
                .process_list
                .iter_mut()
                .find(|process| process.target_id == *id)
                && process.target_count < target.target_num
            {
                process.target_count += 1;
                updated = true;
            }
        }
        if updated {
            changed.push(task.clone());
        }
    }
    changed
}

pub fn sign_in_route(ctx: &Ctx<'_>, commander: Commander, req: Cs21310) -> Option<Reply<Sc21311>> {
    let is_sign_in = req.island_id == 0 && req.pos == 0;
    if !is_sign_in && req.island_id != commander.0 {
        let now = ctx.clock.unix_seconds();
        let result =
            ctx.player_state?
                .transact_with_peer(commander.0, req.island_id, |visitor, host| {
                    visit_peer_island(visitor, host, req, now, ctx.gamedata)
                });
        return Some(match result {
            Some(Ok((drop_list, update))) => Reply::from(Sc21311 {
                result: 0,
                drop_list,
            })
            .with_push(21314, &update),
            Some(Err(())) | None => Reply::from(Sc21311 {
                result: 1,
                drop_list: Vec::new(),
            }),
        });
    }
    let result = transaction(ctx, commander, |s, now, region| {
        let (drops, update) = sign_in(s, req, now, region)?;
        let tasks = if is_sign_in {
            sign_in_tasks(s, ctx.gamedata.map(|data| &data.island))
        } else {
            vec![]
        };
        Some((drops, update, tasks))
    })?;
    Some(match result {
        Ok((drop_list, update, tasks)) => {
            let reply = Reply::from(Sc21311 {
                result: 0,
                drop_list,
            })
            .with_push(21314, &update);
            if tasks.is_empty() {
                reply
            } else {
                reply.with_push(21040, &Sc21040 { task_list: tasks })
            }
        }
        Err(_) => Sc21311 {
            result: 1,
            drop_list: vec![],
        }
        .into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn island_social_access_agora_and_daily_gifts() {
        let mut s = crate::island::snapshot::initial(42, None);
        access(
            &mut s,
            Cs21302 {
                cmd: 1,
                user_id_list: vec![5],
            },
        )
        .unwrap();
        assert_eq!(s.island.private_data.as_ref().unwrap().white_list, vec![5]);
        s.island
            .private_data
            .as_mut()
            .unwrap()
            .item_list
            .push(PbIslandItem {
                id: AGORA_COST_ITEM,
                num: 5,
            });
        upgrade(&mut s, Cs21305 { r#type: 0 }).unwrap();
        assert_eq!(s.island.public_data.agora_level, 2);
        let (_, update) = sign_in(
            &mut s,
            Cs21310 {
                island_id: 0,
                pos: 0,
            },
            100000,
            "JP",
        )
        .unwrap();
        assert_eq!(update.gift_count, 6);
        let (drops, update) = sign_in(
            &mut s,
            Cs21310 {
                island_id: 42,
                pos: 1,
            },
            100001,
            "JP",
        )
        .unwrap();
        assert_eq!((drops[0].id, update.gift_count), (4, 5));
        assert!(
            sign_in(
                &mut s,
                Cs21310 {
                    island_id: 42,
                    pos: 2
                },
                100002,
                "JP"
            )
            .is_none()
        );
    }
}
