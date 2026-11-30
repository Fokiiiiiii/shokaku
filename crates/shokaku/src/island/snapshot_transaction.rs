use crate::network::router::{Commander, Ctx};
use crate::proto::*;
use prost::Message;
pub(super) fn transact<T>(
    ctx: &Ctx<'_>,
    commander: Commander,
    f: impl FnOnce(
        &mut Sc21201,
        &crate::island::config::IslandConfig,
        u32,
        &str,
        &mut crate::player::document::PlayerDocument,
    ) -> Option<T>,
) -> Option<Result<T, crate::player::store::StoreError<()>>> {
    let config = &ctx.gamedata?.island;
    ctx.player_state?.write(Some(commander.0), |doc| {
        let mut snapshot = match &doc.island {
            Some(saved) => Sc21201::decode(saved.snapshot.as_slice()).map_err(|_| ())?,
            None => crate::island::snapshot::initial(commander.0, ctx.gamedata),
        };
        let region = doc.region.clone();
        let value = f(
            &mut snapshot,
            config,
            ctx.clock.unix_seconds(),
            &region,
            doc,
        )
        .ok_or(())?;
        let saved = crate::island::snapshot::IslandState {
            snapshot: snapshot.encode_to_vec(),
        };
        if !saved.valid(commander.0) {
            return Err(());
        }
        doc.island = Some(saved);
        Ok(value)
    })
}
