use super::child_state::{INVALID, decode_child, store_result};
use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{
        ChildDrop, ChildInfo, ChildItem, Cs27035, Cs27037, Cs27039, Sc27036, Sc27038, Sc27040,
    },
};
use prost::Message;

const EXTRA_ATTR_AMOUNT: u32 = 5;
const TARGET_DROPS: &[(u32, u32)] = &[
    (1, 201),
    (2, 202),
    (3, 203),
    (4, 204),
    (11, 205),
    (12, 206),
    (13, 207),
    (14, 208),
    (21, 209),
    (22, 210),
    (23, 211),
    (24, 212),
    (31, 213),
    (32, 214),
    (33, 215),
    (34, 216),
    (35, 217),
    (36, 218),
    (41, 213),
    (42, 214),
    (43, 215),
    (44, 216),
    (45, 217),
    (46, 218),
    (51, 213),
    (52, 214),
    (53, 215),
    (54, 216),
    (55, 217),
    (56, 218),
];

pub struct GetTargetAward;
impl Packet for GetTargetAward {
    const REQUEST: u16 = 27035;
    const RESPONSE: u16 = 27036;
    type Request = Cs27035;
    type Response = Sc27036;
}

pub struct AddTaskProgress;
impl Packet for AddTaskProgress {
    const REQUEST: u16 = 27037;
    const RESPONSE: u16 = 27038;
    type Request = Cs27037;
    type Response = Sc27038;
}

pub struct AddExtraAttr;
impl Packet for AddExtraAttr {
    const REQUEST: u16 = 27039;
    const RESPONSE: u16 = 27040;
    type Request = Cs27039;
    type Response = Sc27040;
}
pub fn get_target_award(ctx: &Ctx<'_>, commander: Commander, request: Cs27035) -> Option<Sc27036> {
    let mut response = Sc27036 {
        result: INVALID,
        drops: Vec::new(),
    };
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        if request.r#type != 0 {
            return Err(INVALID);
        }
        let mut child = decode_child(document.educate.as_deref())?;
        let Some((_, item_id)) = TARGET_DROPS.iter().find(|(id, _)| *id == child.target) else {
            return Err(INVALID);
        };
        if child.had_target_stage_award != 0 {
            return Err(INVALID);
        }
        child.had_target_stage_award = 1;
        let drop = ChildDrop {
            r#type: 3,
            id: *item_id,
            number: 1,
        };
        if let Some(item) = ctx
            .gamedata
            .and_then(|data| data.world_config("child_item", *item_id))
        {
            for effect in
                super::plans_and_site_progress::configured_drops(&item["display"]).ok_or(INVALID)?
            {
                super::plans_and_site_progress::apply_drop(&mut child, &effect);
            }
        }
        add_item(&mut child, *item_id, 1);
        response.drops.push(drop);
        document.educate = Some(child.encode_to_vec());
        Ok(())
    })?;
    response.result = store_result(result);
    if response.result != 0 {
        response.drops.clear();
    }
    Some(response)
}

pub fn add_task_progress(ctx: &Ctx<'_>, commander: Commander, request: Cs27037) -> Option<Sc27038> {
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        if !(1..=3).contains(&request.type_1) {
            return Err(INVALID);
        }
        let mut child = decode_child(document.educate.as_deref())?;
        let mut changed = false;
        for progress in request.progresses {
            if let Some(task) = child
                .tasks
                .iter_mut()
                .find(|task| task.id == progress.task_id)
            {
                task.progress = task.progress.saturating_add(progress.progress);
                changed = true;
            }
        }
        if changed {
            document.educate = Some(child.encode_to_vec());
        }
        Ok(())
    })?;
    Some(Sc27038 {
        result: store_result(result),
    })
}

pub fn add_extra_attr(ctx: &Ctx<'_>, commander: Commander, request: Cs27039) -> Option<Sc27040> {
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        let mut child = decode_child(document.educate.as_deref())?;
        let config = ctx
            .gamedata
            .and_then(|data| data.world_config("child_data", child.tid));
        let allowed = config
            .and_then(|row| row["attr_2_list"].as_array())
            .map_or_else(
                || (201..=203).contains(&request.attr_id),
                |ids| {
                    ids.iter()
                        .any(|id| id.as_u64() == Some(u64::from(request.attr_id)))
                },
            );
        if !allowed {
            return Err(INVALID);
        }
        let amount = config
            .and_then(|row| super::new_rules::field(row, "attr_2_add"))
            .unwrap_or(EXTRA_ATTR_AMOUNT);
        if child.had_adjustment != 0 {
            return Err(INVALID);
        }
        let Some(attr) = child
            .attrs
            .iter_mut()
            .find(|attr| attr.id == request.attr_id)
        else {
            return Err(INVALID);
        };
        attr.val = attr.val.saturating_add(amount);
        child.had_adjustment = 1;
        document.educate = Some(child.encode_to_vec());
        Ok(())
    })?;
    Some(Sc27040 {
        result: store_result(result),
    })
}
fn add_item(child: &mut ChildInfo, id: u32, amount: u32) {
    if let Some(item) = child.items.iter_mut().find(|item| item.id == id) {
        item.num = item.num.saturating_add(amount);
    } else {
        child.items.push(ChildItem { id, num: amount });
    }
}
