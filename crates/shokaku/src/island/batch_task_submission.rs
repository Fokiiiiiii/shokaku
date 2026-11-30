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
packet!(SubmitAll, Cs21041, Sc21042, 21041);
pub fn submit_all(ctx: &Ctx<'_>, commander: Commander, req: Cs21041) -> Option<Sc21042> {
    let result =
        crate::island::tasks::transaction_document(ctx, commander, |s, c, now, region, doc| {
            let mut drops = Vec::new();
            for id in req.task_ids {
                drops.extend(crate::island::tasks::submit_task(
                    s,
                    c,
                    id,
                    now,
                    region,
                    doc,
                    |doc, item, count| {
                        crate::activity::event_shop::grant_island_virtual_item(
                            ctx, doc, item, count,
                        )
                    },
                )?);
            }
            Some(drops)
        })?;
    Some(match result {
        Ok(drop_list) => Sc21042 {
            result: 0,
            drop_list,
        },
        Err(_) => Sc21042 {
            result: 1,
            drop_list: vec![],
        },
    })
}
