use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::*,
};
use prost::Message;
use std::collections::BTreeSet;

pub struct Mark;
impl Packet for Mark {
    const REQUEST: u16 = 28026;
    const RESPONSE: u16 = 28027;
    type Request = Cs28026;
    type Response = Sc28027;
}

fn apply(ins: &mut ApartmentIns, request: &Cs28026, now: u32) -> Result<(), ()> {
    let ids: BTreeSet<_> = request.id_list.iter().copied().collect();
    if ids.len() != request.id_list.len()
        || ids.contains(&0)
        || ids.len() > 512
        || !(1..=6).contains(&request.r#type)
        || (request.r#type != 1 && ids.len() != 1)
    {
        return Err(());
    }
    for id in ids {
        match request.r#type {
            1 => {
                ins.comm_list
                    .iter_mut()
                    .find(|v| v.id == id)
                    .ok_or(())?
                    .read_flag = 1
            }
            2 => {
                ins.phone_list
                    .iter_mut()
                    .find(|v| v.id == id)
                    .ok_or(())?
                    .read_flag = 1
            }
            kind => {
                let post = ins.friend_list.iter_mut().find(|v| v.id == id).ok_or(())?;
                match kind {
                    3 => post.read_flag = 1,
                    4 => post.good_flag = 1,
                    5 => (),
                    6 => post.exit_time = now,
                    _ => return Err(()),
                }
            }
        }
    }
    Ok(())
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, request: Cs28026) -> Option<Sc28027> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc.dorm3d.clone().unwrap_or_default();
        let mut ins = state
            .ins
            .get(&request.ship_id)
            .and_then(|bytes| ApartmentIns::decode(bytes.as_slice()).ok())
            .or_else(|| {
                ctx.snapshot
                    .and_then(|snapshot| snapshot.payload(28000))
                    .and_then(|bytes| Sc28000::decode(bytes).ok())
                    .and_then(|snapshot| {
                        snapshot
                            .ins
                            .into_iter()
                            .find(|v| v.ship_group == request.ship_id)
                    })
            })
            .ok_or(())?;
        apply(&mut ins, &request, ctx.clock.unix_seconds())?;
        state.ins.insert(request.ship_id, ins.encode_to_vec());
        if !crate::dorm3d::overview::valid_state(&state) {
            return Err(());
        }
        doc.dorm3d = Some(state);
        Ok::<_, ()>(())
    })?;
    Some(Sc28027 {
        result: u32::from(result.is_err()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn marks_unlocked_content_and_rejects_invalid_ids() {
        let mut ins = ApartmentIns {
            ship_group: 1,
            comm_list: vec![CommInfo {
                id: 3,
                ..Default::default()
            }],
            phone_list: vec![PhoneInfo {
                id: 4,
                ..Default::default()
            }],
            friend_list: vec![FriendCircleInfo {
                id: 5,
                ..Default::default()
            }],
            ..Default::default()
        };
        for (kind, id) in [(1, 3), (2, 4), (3, 5), (4, 5), (5, 5), (6, 5)] {
            apply(
                &mut ins,
                &Cs28026 {
                    ship_id: 1,
                    r#type: kind,
                    id_list: vec![id],
                },
                123,
            )
            .unwrap();
        }
        assert_eq!(ins.comm_list[0].read_flag, 1);
        assert_eq!(ins.phone_list[0].read_flag, 1);
        assert_eq!(
            (
                ins.friend_list[0].read_flag,
                ins.friend_list[0].good_flag,
                ins.friend_list[0].exit_time
            ),
            (1, 1, 123)
        );
        assert!(
            apply(
                &mut ins,
                &Cs28026 {
                    ship_id: 1,
                    r#type: 3,
                    id_list: vec![9]
                },
                123
            )
            .is_err()
        );
        assert!(
            apply(
                &mut ins,
                &Cs28026 {
                    ship_id: 1,
                    r#type: 1,
                    id_list: vec![3, 3]
                },
                123
            )
            .is_err()
        );
    }
}
