use crate::{network::router::Ctx, player::document::PlayerDocument, proto};
use prost::Message;

pub(crate) fn read_dorm(ctx: &Ctx<'_>, doc: &PlayerDocument) -> Option<proto::Sc19001> {
    if let Some(state) = &doc.backyard {
        if !state.valid() {
            return None;
        }
        proto::Sc19001::decode(state.snapshot.as_slice()).ok()
    } else {
        proto::Sc19001::decode(ctx.snapshot?.payload(19001)?).ok()
    }
}

pub(crate) fn save_dorm(doc: &mut PlayerDocument, dorm: &proto::Sc19001) {
    doc.backyard = Some(crate::backyard::dorm_state::BackyardState {
        snapshot: dorm.encode_to_vec(),
        ship_intimacy: doc
            .backyard
            .as_ref()
            .map(|state| state.ship_intimacy.clone())
            .unwrap_or_default(),
    });
}
