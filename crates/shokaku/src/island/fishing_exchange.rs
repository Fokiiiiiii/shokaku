use prost::Message;

use crate::network::router::{Commander, Ctx};
use crate::proto::*;

macro_rules! packet {
    ($name:ident, $request:ty, $response:ty, $id:expr) => {
        pub struct $name;
        impl crate::packet::Packet for $name {
            const REQUEST: u16 = $id;
            const RESPONSE: u16 = $id + 1;
            type Request = $request;
            type Response = $response;
        }
    };
}
packet!(Finish, Cs21062, Sc21063, 21062);
packet!(Bait, Cs21064, Sc21065, 21064);
packet!(Exchange, Cs21066, Sc21067, 21066);
packet!(Enter, Cs21202, Sc21203, 21202);

pub fn finish(ctx: &Ctx<'_>, commander: Commander, req: Cs21062) -> Option<Sc21063> {
    let result = crate::island::tasks::transaction_document(ctx, commander, |s, c, _, _, doc| {
        let cast = doc.island_cast.as_ref()?;
        if cast.island_id != req.island_id
            || cast.point_id != req.point_id
            || !(1..=3).contains(&req.end_result)
        {
            return None;
        }
        if req.end_result == 3 {
            let fish = c.fish.get(&cast.fish_id)?;
            let id = if fish.item_id == 0 {
                cast.fish_id
            } else {
                fish.item_id
            };
            let private = s.island.private_data.as_mut()?;
            if let Some(record) = private
                .fish_sys
                .fish_weight
                .iter_mut()
                .find(|r| r.fish_id == cast.fish_id)
            {
                record.min_weight = record.min_weight.min(cast.weight);
                record.max_weight = record.max_weight.max(cast.weight);
                record.gold_state |= cast.gold_state;
            } else {
                private.fish_sys.fish_weight.push(PbFishWeight {
                    fish_id: cast.fish_id,
                    min_weight: cast.weight,
                    max_weight: cast.weight,
                    gold_state: cast.gold_state,
                });
            }
            add_item(&mut private.item_list, id, 1)?;
        }
        doc.island_cast = None;
        Some(())
    })?;
    Some(Sc21063 {
        result: u32::from(result.is_err()),
    })
}

fn add_item(items: &mut Vec<PbIslandItem>, id: u32, amount: u32) -> Option<()> {
    if let Some(item) = items.iter_mut().find(|v| v.id == id) {
        item.num = item.num.checked_add(amount)?;
    } else {
        items.push(PbIslandItem { id, num: amount });
    }
    Some(())
}

pub fn bait(ctx: &Ctx<'_>, commander: Commander, req: Cs21064) -> Option<Sc21065> {
    let result = crate::island::tasks::transaction(ctx, commander, |s, c, _, _| {
        if c.items.get(&req.bait_id)?.usage != "usage_fish" {
            return None;
        }
        s.island.private_data.as_mut()?.fish_sys.old_bait = req.bait_id;
        Some(())
    })?;
    Some(Sc21065 {
        result: u32::from(result.is_err()),
    })
}

pub fn exchange(ctx: &Ctx<'_>, commander: Commander, req: Cs21066) -> Option<Sc21067> {
    let result = crate::island::tasks::transaction(ctx, commander, |s, c, _, _| {
        if req.makes.is_empty() {
            return None;
        }
        let items = &mut s.island.private_data.as_mut()?.item_list;
        let mut drops = Vec::new();
        for entry in req.makes {
            let row = c.exchanges.get(&entry.make_id)?;
            if entry.num == 0 {
                return None;
            }
            let origin = items.iter_mut().find(|v| v.id == row.origin_item)?;
            origin.num = origin.num.checked_sub(entry.num)?;
            let amount = row.target_num.checked_mul(entry.num)?;
            add_item(items, row.target_item, amount)?;
            drops.push(Dropinfo {
                r#type: 41,
                id: row.target_item,
                number: amount,
            });
        }
        items.retain(|v| v.num > 0);
        Some(drops)
    })?;
    Some(match result {
        Ok(drop_list) => Sc21067 {
            result: 0,
            drop_list,
        },
        Err(_) => Sc21067 {
            result: 1,
            drop_list: vec![],
        },
    })
}

pub fn enter(ctx: &Ctx<'_>, commander: Commander, req: Cs21202) -> Option<Sc21203> {
    let code = req
        .code
        .as_deref()
        .filter(|code| !code.is_empty() && *code != "0");
    let state = ctx.player_state?;
    let seed = ctx
        .snapshot
        .and_then(|snapshot| Sc50000::decode(snapshot.payload(50000)?).ok());
    let result = state.write_island_presence(commander.0, None, |doc| {
        let owner = doc.commander_id;
        let own_code = doc
            .island
            .as_ref()
            .and_then(|saved| Sc21201::decode(saved.snapshot.as_slice()).ok())
            .and_then(|island| {
                island
                    .island
                    .private_data
                    .map(|private| private.invite_code)
            });
        let target = if (code.is_none() && req.island_id == owner)
            || (req.island_id == 0 && code.is_some() && own_code.as_deref() == code)
        {
            owner
        } else {
            if code.is_some() && req.island_id != 0 {
                return Err(());
            }
            let allowed = |id: u32, peer: &crate::social::friend_social_extra::LocalPeer| {
                let island = peer.island()?;
                let private = island.island.private_data?;
                let flags = island.island.public_data.flag_list;
                if private.black_list.contains(&owner) {
                    return None;
                }
                if let Some(code) = code {
                    return (flags.contains(&4) && private.invite_code == code).then_some(id);
                }
                let friend = doc.friend_social.as_ref().map_or_else(
                    || {
                        seed.as_ref().is_some_and(|seed| {
                            seed.friend_list.iter().any(|profile| profile.id == id)
                        })
                    },
                    |social| {
                        social.friends.iter().any(|bytes| {
                            FriendInfo::decode(bytes.as_slice())
                                .is_ok_and(|profile| profile.id == id)
                        })
                    },
                );
                (private.white_list.contains(&owner)
                    || flags.contains(&1)
                    || (flags.contains(&2) && friend))
                    .then_some(id)
            };
            if code.is_some() {
                doc.local_peers
                    .iter()
                    .find_map(|(&id, peer)| allowed(id, peer))
                    .ok_or(())?
            } else {
                allowed(
                    req.island_id,
                    doc.local_peers.get(&req.island_id).ok_or(())?,
                )
                .ok_or(())?
            }
        };
        let presence = doc.island_presence.get_or_insert_with(Default::default);
        if presence.visiting != (target != owner).then_some(target) {
            *presence = Default::default();
        }
        presence.visiting = (target != owner).then_some(target);
        presence.map_id = 0;
        Ok(target)
    })?;
    let target = result.ok();
    Some(Sc21203 {
        result: u32::from(target.is_none()),
        player_list: target
            .map(|_| entering_player(ctx, commander))
            .into_iter()
            .collect(),
        island_id: target.unwrap_or(req.island_id),
        pos: 0,
        cd: 0,
    })
}

fn entering_player(ctx: &Ctx<'_>, commander: Commander) -> PbPlayer {
    let profile = ctx
        .snapshot
        .and_then(|snapshot| Sc11003::decode(snapshot.payload(11003)?).ok())
        .unwrap_or_default();
    let (name, dress) = ctx
        .player_state
        .and_then(|state| {
            state.read(Some(commander.0), |doc| {
                let name = doc.commander.as_ref().and_then(|data| data.name.clone());
                let dress = doc.island.as_ref().and_then(|saved| {
                    let island = Sc21201::decode(saved.snapshot.as_slice()).ok()?.island;
                    Some(island.private_data?.user_dress)
                });
                (name, dress)
            })
        })
        .unwrap_or_default();
    let dress = dress.unwrap_or_default();
    let dress_color = dress
        .had_dress
        .iter()
        .filter(|item| item.color != 0 && dress.cur_dress.iter().any(|worn| worn.id == item.id))
        .map(|item| PbDressColor {
            id: item.id,
            color: item.color,
        })
        .collect();
    PbPlayer {
        id: commander.0,
        state: 1,
        name: name.unwrap_or(profile.name),
        level: profile.level,
        display: profile.display.unwrap_or_default(),
        map_id: 0,
        cur_dress: dress.cur_dress,
        dress_color,
    }
}
