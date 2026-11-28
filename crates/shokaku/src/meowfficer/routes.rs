use crate::network::router::Router;
use crate::network::routes::packet;
use crate::{packet::Packet, proto::*};

packet!(CommanderBuild, Cs25002, Sc25003, 25002);
packet!(CommanderClaim, Cs25004, Sc25005, 25004);
packet!(CommanderReserve, Cs25018, Sc25019, 25018);
packet!(CommanderReset, Cs25014, Sc25015, 25014);
packet!(CommanderEquip, Cs25006, Sc25007, 25006);
packet!(CommanderRename, Cs25020, Sc25021, 25020);
pub struct CommanderPreset;
impl Packet for CommanderPreset {
    const REQUEST: u16 = 25022;
    const RESPONSE: u16 = 25023;
    type Request = Cs25022;
    type Response = Sc25023;
    fn valid_payload(payload: &[u8]) -> bool {
        use crate::packet::Required;
        crate::wire::WireMessage::parse(payload).is_some_and(|wire| {
            wire.repeated(2).all(|value| {
                value
                    .as_bytes()
                    .is_some_and(|bytes| crate::wire::has_fields(bytes, Commandersinfo::REQUIRED))
            })
        })
    }
}
packet!(CommanderPresetRename, Cs25024, Sc25025, 25024);
packet!(CommanderLock, Cs25016, Sc25017, 25016);
packet!(CommanderFeed, Cs25008, Sc25009, 25008);
packet!(CommanderTalentFetch, Cs25010, Sc25011, 25010);
packet!(CommanderHome, Cs25026, Sc25027, 25026);
packet!(CommanderOperation, Cs25028, Sc25029, 25028);
packet!(CommanderPlacement, Cs25030, Sc25031, 25030);
packet!(CommanderStyle, Cs25032, Sc25033, 25032);
packet!(CommanderUpgrade, Cs25008, Sc25009, 25008);
packet!(CommanderFetchTalent, Cs25010, Sc25011, 25010);
packet!(CommanderLearnTalent, Cs25012, Sc25013, 25012);
packet!(CommanderScene, Cs25036, Sc25035, 25036);
packet!(CommanderBoxes, Cs25034, Sc25035, 25034);
packet!(CommanderQuickFinish, Cs25037, Sc25038, 25037);

pub(crate) fn register(router: Router) -> Router {
    router
        .authed::<CommanderBuild, _>(crate::meowfficer::build::build_route)
        .authed::<CommanderClaim, _>(crate::meowfficer::build::claim_route)
        .authed::<CommanderReserve, _>(crate::meowfficer::economy::reserve)
        .authed::<crate::meowfficer::commander_talent::Learn, _>(
            crate::meowfficer::commander_talent::route,
        )
        .authed_with_pushes::<CommanderReset, _>(crate::meowfficer::training::reset_route)
        .authed::<CommanderEquip, _>(crate::meowfficer::fleet::equip_route)
        .authed_with_pushes::<CommanderRename, _>(crate::meowfficer::fleet::rename_route)
        .authed::<CommanderPreset, _>(crate::meowfficer::fleet::preset_route)
        .authed::<CommanderPresetRename, _>(crate::meowfficer::fleet::preset_rename_route)
        .authed_with_pushes::<CommanderLock, _>(crate::meowfficer::lock::route)
        .authed::<CommanderFeed, _>(crate::meowfficer::upgrade::feed_route)
        .authed::<CommanderTalentFetch, _>(crate::meowfficer::upgrade::talent_route)
        .authed::<CommanderHome, _>(crate::meowfficer::overview::home_route)
        .authed::<CommanderOperation, _>(crate::meowfficer::operation::route)
        .authed::<CommanderPlacement, _>(crate::meowfficer::placement::route)
        .authed::<CommanderStyle, _>(crate::meowfficer::home::style_route)
        .authed_silent::<CommanderScene, _>(crate::meowfficer::home::scene_route)
        .authed::<CommanderBoxes, _>(crate::meowfficer::overview::boxes_route)
        .authed::<CommanderQuickFinish, _>(crate::meowfficer::quick::route)
}
