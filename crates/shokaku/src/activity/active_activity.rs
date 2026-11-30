use crate::{
    network::router::Ctx,
    proto::{self, Activityinfo},
};
use prost::Message;
use serde_json::Value;

pub(super) fn activity<'a>(ctx: &'a Ctx<'a>, id: u32) -> Option<(u64, Activityinfo, &'a Value)> {
    let snapshot = ctx.snapshot?;
    let infos = proto::Sc11200::decode(snapshot.payload(11200)?).ok()?;
    let info = infos.activity_list.iter().find(|info| info.id == id)?;
    if info.stop_time <= ctx.clock.unix_seconds() {
        return None;
    }
    let template = ctx.gamedata?.world_config("activity_template", id)?;
    let kind = template.get("type")?.as_u64()?;
    Some((kind, info.clone(), template))
}
