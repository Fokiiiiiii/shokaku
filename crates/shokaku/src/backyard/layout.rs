use crate::{
    network::router::{Commander, Ctx, Reply},
    packet::Packet,
    player::{document::PlayerDocument, store::StoreError},
    proto,
};
use prost::Message;
use std::collections::BTreeMap;

const RESULT_OK: u32 = 0;
const RESULT_FAILED: u32 = 1;
const MAX_THEME_SLOTS: u32 = 10;
const MAX_THEME_NAME_CHARS: usize = 20;
pub(crate) const MAX_PLACED_FURNITURE: usize = 512;

pub struct RemoveShip;
impl Packet for RemoveShip {
    const REQUEST: u16 = 19004;
    const RESPONSE: u16 = 19005;
    type Request = proto::Cs19004;
    type Response = proto::Sc19005;
}

pub struct PutFurniture;
impl Packet for PutFurniture {
    const REQUEST: u16 = 19008;
    const RESPONSE: u16 = 0;
    type Request = proto::Cs19008;
    type Response = ();

    fn valid_payload(payload: &[u8]) -> bool {
        crate::wire::WireMessage::parse(payload).is_some_and(|wire| {
            wire.repeated(2)
                .all(|value| value.as_bytes().is_some_and(valid_furniture_wire))
        })
    }
}

pub struct SaveTheme;
impl Packet for SaveTheme {
    const REQUEST: u16 = 19020;
    const RESPONSE: u16 = 19021;
    type Request = proto::Cs19020;
    type Response = proto::Sc19021;

    fn valid_payload(payload: &[u8]) -> bool {
        crate::wire::WireMessage::parse(payload).is_some_and(|wire| {
            wire.repeated(3)
                .all(|value| value.as_bytes().is_some_and(valid_furniture_wire))
        })
    }
}

pub struct DeleteTheme;
impl Packet for DeleteTheme {
    const REQUEST: u16 = 19022;
    const RESPONSE: u16 = 19023;
    type Request = proto::Cs19022;
    type Response = proto::Sc19023;
}

pub fn remove_ship(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs19004,
) -> Option<Reply<proto::Sc19005>> {
    let result = ctx.player_state.and_then(|state| {
        state.write(Some(commander.0), |doc| {
            let mut dorm = read_dorm(ctx, doc).ok_or(())?;
            let index = dorm
                .ship_list
                .iter()
                .position(|ship| ship.id == request.ship_id && ship.id != 0)
                .ok_or(())?;
            let (exp, consumed_food) = if dorm.ship_list[index].floor == 1 {
                let (exp, food, _, _) =
                    super::ship_experience::settlement_for(ctx, &dorm, ctx.clock.unix_seconds());
                let training = dorm.ship_list.iter().filter(|ship| ship.floor == 1).count() as u32;
                let awarded = super::ship_experience::award_exp(ctx, doc, request.ship_id, exp)?;
                (awarded, food / training)
            } else {
                (0, 0)
            };
            dorm.food -= consumed_food;
            dorm.ship_list.remove(index);
            if let Some(progress) = &mut doc.backyard_pop {
                progress.last_tick.remove(&request.ship_id);
            }
            if consumed_food > 0
                && let Some(data) = ctx.gamedata
            {
                crate::backyard::dorm_state::add_starter_furniture(&mut dorm, data);
            }
            save_dorm(doc, &dorm);
            Ok::<_, ()>((exp, (consumed_food > 0).then_some(dorm)))
        })
    });
    Some(match result.and_then(Result::ok) {
        Some((exp, dorm)) => {
            let reply = Reply::from(proto::Sc19005 {
                result: RESULT_OK,
                exp,
            });
            match dorm {
                Some(dorm) => reply.with_push(19001, &dorm),
                None => reply,
            }
        }
        None => Reply::from(proto::Sc19005 {
            result: RESULT_FAILED,
            exp: 0,
        }),
    })
}

pub fn put_furniture(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs19008,
) -> Option<Reply<()>> {
    let outcome = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut dorm = read_dorm(ctx, doc).ok_or(())?;
        if let Some(data) = ctx.gamedata {
            crate::backyard::dorm_state::add_starter_furniture(&mut dorm, data);
        }
        if !valid_furniture_layout(&dorm, &request) {
            return Err(());
        }
        let floor = proto::Furfloorputinfo {
            floor: request.floor,
            furniture_put_list: request.furniture_put_list,
        };
        if let Some(existing) = dorm
            .furniture_put_list
            .iter_mut()
            .find(|existing| existing.floor == floor.floor)
        {
            *existing = floor;
        } else {
            dorm.furniture_put_list.push(floor);
        }
        save_dorm(doc, &dorm);
        Ok(())
    })?;
    let reply = Reply::from(());
    if let Err(StoreError::Persist(error)) = outcome {
        eprintln!(
            "Could not save backyard furniture layout for {}: {error}",
            commander.0
        );
        return Some(reply.with_push(
            50101,
            &proto::Sc50101 {
                player: proto::PlayerInfo::default(),
                r#type: 100,
                content: "家具の配置を保存できませんでした。もう一度お試しください。".into(),
            },
        ));
    }
    Some(reply)
}

pub fn save_theme(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs19020,
) -> Option<proto::Sc19021> {
    let valid = (1..=MAX_THEME_SLOTS).contains(&request.id)
        && !request.name.trim().is_empty()
        && request.name.chars().count() <= MAX_THEME_NAME_CHARS
        && !request.name.chars().any(char::is_control)
        && request.furniture_put_list.len() <= MAX_PLACED_FURNITURE
        && valid_theme_furniture(&request.furniture_put_list);
    let result = if valid {
        ctx.player_state
            .and_then(|state| {
                state
                    .write(Some(commander.0), |doc| {
                        let id = theme_id(commander.0, request.id);
                        let mut lists = doc.theme_lists.clone().unwrap_or_default();
                        if !lists
                            .custom
                            .contains_key(&theme_id(commander.0, request.id))
                            && lists.custom.len() >= MAX_THEME_SLOTS as usize
                        {
                            return Ok::<u32, ()>(RESULT_FAILED);
                        }
                        lists.custom.insert(
                            id.clone(),
                            proto::Dormtheme {
                                id,
                                name: request.name.clone(),
                                furniture_put_list: request.furniture_put_list.clone(),
                                user_id: commander.0,
                                pos: request.id,
                                like_count: 0,
                                fav_count: 0,
                                upload_time: 0,
                                icon_image_md5: String::new(),
                                image_md5: String::new(),
                            }
                            .encode_to_vec(),
                        );
                        let valid_state = lists.valid();
                        if valid_state {
                            doc.theme_lists = Some(lists);
                            Ok::<u32, ()>(RESULT_OK)
                        } else {
                            Ok::<u32, ()>(RESULT_FAILED)
                        }
                    })
                    .and_then(|result| result.ok())
            })
            .unwrap_or(RESULT_FAILED)
    } else {
        RESULT_FAILED
    };
    Some(proto::Sc19021 { result })
}

pub fn delete_theme(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs19022,
) -> Option<proto::Sc19023> {
    let result = if (1..=MAX_THEME_SLOTS).contains(&request.id) {
        ctx.player_state
            .and_then(|state| {
                state
                    .write(Some(commander.0), |doc| {
                        let Some(lists) = doc.theme_lists.as_mut() else {
                            return Ok::<u32, ()>(RESULT_FAILED);
                        };
                        if lists
                            .custom
                            .remove(&theme_id(commander.0, request.id))
                            .is_some()
                        {
                            Ok::<u32, ()>(RESULT_OK)
                        } else {
                            Ok::<u32, ()>(RESULT_FAILED)
                        }
                    })
                    .and_then(|result| result.ok())
            })
            .unwrap_or(RESULT_FAILED)
    } else {
        RESULT_FAILED
    };
    Some(proto::Sc19023 { result })
}

fn read_dorm(ctx: &Ctx<'_>, doc: &PlayerDocument) -> Option<proto::Sc19001> {
    if let Some(state) = &doc.backyard {
        if !state.valid() {
            return None;
        }
        proto::Sc19001::decode(state.snapshot.as_slice()).ok()
    } else {
        proto::Sc19001::decode(ctx.snapshot?.payload(19001)?).ok()
    }
}

fn save_dorm(doc: &mut PlayerDocument, dorm: &proto::Sc19001) {
    doc.backyard = Some(crate::backyard::dorm_state::BackyardState {
        snapshot: dorm.encode_to_vec(),
        ship_intimacy: doc
            .backyard
            .as_ref()
            .map(|state| state.ship_intimacy.clone())
            .unwrap_or_default(),
    });
}

fn valid_furniture_layout(dorm: &proto::Sc19001, request: &proto::Cs19008) -> bool {
    if request.floor == 0 || request.floor > dorm.floor_num || request.floor > 2 {
        return false;
    }
    if request.furniture_put_list.len() > MAX_PLACED_FURNITURE
        || !valid_theme_furniture(&request.furniture_put_list)
    {
        return false;
    }
    let mut owned = BTreeMap::new();
    for furniture in &dorm.furniture_id_list {
        owned.insert(furniture.id, furniture.count);
    }
    let mut placed = BTreeMap::new();
    for furniture in &request.furniture_put_list {
        let Some(id) = furniture.id.parse::<u32>().ok().filter(|id| *id != 0) else {
            return false;
        };
        *placed.entry(id).or_insert(0u32) += 1;
    }
    placed
        .into_iter()
        .all(|(id, count)| owned.get(&id).is_some_and(|available| count <= *available))
}

fn valid_theme_furniture(furniture: &[proto::Furnitureputinfo]) -> bool {
    furniture.iter().all(|item| {
        item.id.parse::<u32>().is_ok_and(|id| id != 0)
            && item
                .child
                .iter()
                .all(|child| child.id.parse::<u32>().is_ok_and(|id| id != 0))
    })
}

fn valid_furniture_wire(bytes: &[u8]) -> bool {
    use crate::packet::Required;
    crate::wire::has_fields(bytes, proto::Furnitureputinfo::REQUIRED)
        && crate::wire::WireMessage::parse(bytes).is_some_and(|wire| {
            wire.repeated(5).all(|value| {
                value
                    .as_bytes()
                    .is_some_and(|child| crate::wire::has_fields(child, proto::Childinfo::REQUIRED))
            })
        })
}

fn theme_id(commander_id: u32, position: u32) -> String {
    format!("{commander_id}{position}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn furniture(id: &str) -> proto::Furnitureputinfo {
        proto::Furnitureputinfo {
            id: id.to_owned(),
            x: 0,
            y: 0,
            dir: 0,
            child: vec![],
            parent: 0,
            ship_id: 0,
        }
    }

    #[test]
    fn furniture_on_a_parent_counts_only_once() {
        let mut table = furniture("1001");
        table.child.push(proto::Childinfo {
            id: "100200".into(),
            x: 1,
            y: 0,
        });
        let dorm = proto::Sc19001 {
            floor_num: 1,
            furniture_id_list: [1001, 1002]
                .into_iter()
                .map(|id| proto::Furnitureinfo {
                    id,
                    count: 1,
                    get_time: None,
                })
                .collect(),
            ..Default::default()
        };
        let mut request = proto::Cs19008 {
            floor: 1,
            furniture_put_list: vec![table, furniture("1002")],
        };
        assert!(valid_furniture_layout(&dorm, &request));
        request.furniture_put_list.push(furniture("1002"));
        assert!(!valid_furniture_layout(&dorm, &request));
    }

    #[test]
    fn backyard_layout_requires_open_floor_and_owned_furniture() {
        let dorm = proto::Sc19001 {
            floor_num: 1,
            furniture_id_list: vec![proto::Furnitureinfo {
                id: 1001,
                count: 1,
                get_time: None,
            }],
            ..Default::default()
        };
        assert!(valid_furniture_layout(
            &dorm,
            &proto::Cs19008 {
                floor: 1,
                furniture_put_list: vec![furniture("1001")],
            }
        ));
        assert!(!valid_furniture_layout(
            &dorm,
            &proto::Cs19008 {
                floor: 2,
                furniture_put_list: vec![furniture("1001")],
            }
        ));
        assert!(!valid_furniture_layout(
            &dorm,
            &proto::Cs19008 {
                floor: 1,
                furniture_put_list: vec![furniture("1002")],
            }
        ));
    }
}
