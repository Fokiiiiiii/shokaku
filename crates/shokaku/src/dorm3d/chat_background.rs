use crate::{
    login::roster::Roster,
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::*,
};
use prost::Message;

pub struct Background;
impl Packet for Background {
    const REQUEST: u16 = 28030;
    const RESPONSE: u16 = 28031;
    type Request = Cs28030;
    type Response = Sc28031;
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, req: Cs28030) -> Option<Sc28031> {
    let snapshot = ctx.snapshot?;
    let state = ctx.player_state?;
    let result = state.write(Some(commander.0), |doc| {
        let mut dorm = doc.dorm3d.clone().unwrap_or_default();
        let mut ins = dorm
            .ins
            .get(&req.ship_id)
            .and_then(|bytes| ApartmentIns::decode(bytes.as_slice()).ok())
            .or_else(|| {
                snapshot
                    .payload(28000)
                    .and_then(|bytes| Sc28000::decode(bytes).ok())
                    .and_then(|s| s.ins.into_iter().find(|i| i.ship_group == req.ship_id))
            })
            .ok_or(())?;
        if req.back_id != 0 {
            let data = ctx.gamedata.ok_or(())?;
            let skin = data.skin(req.back_id).ok_or(())?;
            if skin.ship_group != req.ship_id
                || skin.skin_type == Some(3)
                || skin
                    .no_showing
                    .as_ref()
                    .is_some_and(|v| v.as_str() == Some("1") || v.as_u64() == Some(1))
                || skin.time.as_ref().is_some_and(|v| {
                    (v.as_array().is_some_and(|a| !a.is_empty())
                        || v.as_object().is_some_and(|a| !a.is_empty()))
                        && crate::island::config::timestamp(
                            v.clone(),
                            crate::social::instagram_data::anchor(ctx),
                        )
                        .is_none_or(|start| start >= ctx.clock.unix_seconds())
                })
            {
                return Err(());
            }
            let roster = Roster::new(snapshot, ctx.grant, doc);
            let collection = snapshot
                .payload(17001)
                .and_then(|b| Sc17001::decode(b).ok())
                .unwrap_or_default();
            let available = match skin.skin_type.unwrap_or(0) {
                -1 => true,
                1 => {
                    collection
                        .ship_info_list
                        .iter()
                        .any(|s| s.id == req.ship_id && s.marry_flag != 0)
                        || roster.ships().any(|s| {
                            s.proposed
                                && data
                                    .ship_template(s.template_id)
                                    .is_some_and(|t| t.group_type == req.ship_id)
                        })
                }
                2 => collection.transform_list.contains(&req.ship_id),
                _ => roster
                    .owned_skin_ids(ctx.clock.unix_seconds())
                    .unwrap_or_default()
                    .contains(&req.back_id),
            };
            if !available {
                return Err(());
            }
        }
        ins.cur_back = req.back_id;
        dorm.ins.insert(req.ship_id, ins.encode_to_vec());
        if !crate::dorm3d::overview::valid_state(&dorm) {
            return Err(());
        }
        doc.dorm3d = Some(dorm);
        Ok::<_, ()>(())
    })?;
    Some(Sc28031 {
        result: u32::from(result.is_err()),
    })
}
