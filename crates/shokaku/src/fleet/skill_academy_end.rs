use crate::{network::router::Commander, network::router::Ctx, packet::Packet, proto::*};
use prost::Message;

pub struct EndLesson;
impl Packet for EndLesson {
    const REQUEST: u16 = 22203;
    const RESPONSE: u16 = 22204;
    type Request = Cs22203;
    type Response = Sc22204;
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, request: Cs22203) -> Option<Sc22204> {
    let now = ctx.clock.unix_seconds();
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        let operation = (|| -> Option<u32> {
            if request.r#type > 1 {
                return None;
            }
            let academy = document.skill_academy.as_mut()?;
            let lesson = academy.lessons.get(&request.room_id)?.clone();
            if request.r#type == 0 && now < lesson.finish_time {
                return None;
            }
            let duration = lesson.finish_time.saturating_sub(lesson.start_time).max(1);
            let elapsed = now.saturating_sub(lesson.start_time).min(duration);
            let exp = u64::from(lesson.exp)
                .checked_mul(u64::from(elapsed))?
                .checked_div(u64::from(duration))?
                .try_into()
                .ok()?;
            let bytes = crate::fleet::skill_academy::ship_bytes(document, ctx, lesson.ship_id)?;
            let mut ship = Shipinfo::decode(bytes.as_slice()).ok()?;
            crate::fleet::skill_academy::add_skill_exp(&mut ship, lesson.skill_id, exp, ctx)?;
            document
                .meta_ship_updates
                .insert(lesson.ship_id, ship.encode_to_vec());
            document
                .skill_academy
                .as_mut()?
                .lessons
                .remove(&request.room_id)?;
            Some(exp)
        })();
        operation.ok_or(())
    })?;
    match result {
        Ok(exp) => Some(Sc22204 {
            result: 0,
            exp: Some(exp),
        }),
        Err(_) => Some(Sc22204 {
            result: 1,
            exp: Some(0),
        }),
    }
}
