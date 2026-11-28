use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    player::document::Dorm3dState,
    proto::*,
};
use prost::Message;

pub struct Talk;
impl Packet for Talk {
    const REQUEST: u16 = 28015;
    const RESPONSE: u16 = 28016;
    type Request = Cs28015;
    type Response = Sc28016;
}

fn ship(state: &Dorm3dState, snapshot: &Sc28000, id: u32) -> Option<ApartmentShip> {
    state
        .ships
        .get(&id)
        .and_then(|bytes| ApartmentShip::decode(bytes.as_slice()).ok())
        .or_else(|| snapshot.ships.iter().find(|s| s.ship_group == id).cloned())
}

fn married(collection: &Sc17001, group: u32) -> bool {
    collection
        .ship_info_list
        .iter()
        .any(|ship| ship.id == group && ship.marry_flag != 0)
}

pub fn talk(ctx: &Ctx<'_>, commander: Commander, req: Cs28015) -> Option<Sc28016> {
    let snapshot = ctx
        .snapshot
        .and_then(|s| s.payload(28000))
        .and_then(|bytes| Sc28000::decode(bytes).ok())
        .unwrap_or_default();
    let result = ctx.player_state.and_then(|store| {
        store.write(Some(commander.0), |doc| {
            let row = ctx
                .gamedata
                .and_then(|g| g.dorm3d("dialogue_group", req.dialog_id))
                .ok_or(())?;
            let id = row
                .get("char_id")
                .and_then(|v| v.as_u64())
                .and_then(|v| u32::try_from(v).ok())
                .ok_or(())?;
            let mut state = doc.dorm3d.clone().unwrap_or_default();
            let mut character = ship(&state, &snapshot, id).ok_or(())?;
            if !character.dialogues.contains(&req.dialog_id) {
                let unlock = row.get("unlock").ok_or(())?;
                let value = |i: usize| {
                    unlock
                        .as_array()
                        .and_then(|items| items.get(i))
                        .or_else(|| {
                            unlock
                                .as_object()
                                .and_then(|items| items.get(&(i + 1).to_string()))
                        })
                        .and_then(|v| v.as_u64())
                        .and_then(|v| u32::try_from(v).ok())
                };
                let valid = match value(0) {
                    None => {
                        unlock.as_array().is_some_and(|v| v.is_empty())
                            || unlock.as_object().is_some_and(|v| v.is_empty())
                            || unlock.as_str() == Some("")
                    }
                    Some(1) => value(1)
                        .and_then(|id| ship(&state, &snapshot, id))
                        .zip(value(2))
                        .is_some_and(|(s, level)| s.favor_lv >= level),
                    Some(3) => value(1).is_some_and(|id| {
                        state
                            .gifts
                            .get(&id)
                            .map(|v| v[1])
                            .or_else(|| {
                                snapshot
                                    .gifts
                                    .iter()
                                    .find(|g| g.gift_id == id)
                                    .map(|g| g.used_number)
                            })
                            .unwrap_or(0)
                            > 0
                    }),
                    Some(4) => value(1).is_some_and(|group| {
                        let collection = ctx
                            .snapshot
                            .and_then(|s| s.payload(17001))
                            .and_then(|bytes| Sc17001::decode(bytes).ok())
                            .is_some_and(|collection| married(&collection, group));
                        collection
                            || ctx.grant.is_some_and(|grant| {
                                grant.ships.iter().any(|ship| {
                                    ship.propose != 0
                                        && ctx
                                            .gamedata
                                            .and_then(|data| data.ship_template(ship.template_id))
                                            .is_some_and(|template| template.group_type == group)
                                })
                            })
                    }),
                    _ => false,
                };
                if !valid {
                    return Err(());
                }
                character.dialogues.push(req.dialog_id);
                state.ships.insert(id, character.encode_to_vec());
                if !crate::dorm3d::overview::valid_state(&state) {
                    return Err(());
                }
                doc.dorm3d = Some(state);
            }
            Ok::<_, ()>(())
        })
    });
    Some(Sc28016 {
        result: u32::from(!matches!(result, Some(Ok(())))),
        drop_list: vec![],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marriage_unlock_checks_collection_group_and_flag() {
        let collection = Sc17001 {
            ship_info_list: vec![ShipStatisticsInfo {
                id: 20220,
                marry_flag: 1,
                ..Default::default()
            }],
            ..Default::default()
        };
        assert!(married(&collection, 20220));
        assert!(!married(&collection, 20221));
        let unmarried = Sc17001 {
            ship_info_list: vec![ShipStatisticsInfo {
                id: 20220,
                marry_flag: 0,
                ..Default::default()
            }],
            ..Default::default()
        };
        assert!(!married(&unmarried, 20220));
    }
}
