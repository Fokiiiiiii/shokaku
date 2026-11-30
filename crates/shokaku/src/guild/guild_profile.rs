use crate::{network::router::Ctx, proto};
use prost::Message;

pub(crate) fn profile_display(
    snapshot: Option<&crate::login::snapshot::Snapshot>,
) -> Option<proto::Displayinfo> {
    let snapshot = snapshot?;
    let profile = proto::Sc11003::decode(snapshot.payload(11003)?).ok()?;
    profile
        .display
        .filter(|display| display.icon != 0)
        .or_else(|| {
            let ships = proto::Sc12001::decode(snapshot.payload(12001)?).ok()?;
            let ship = ships
                .shiplist
                .into_iter()
                .find(|ship| ship.template_id != 0)?;
            Some(proto::Displayinfo {
                icon: ship.template_id,
                ..Default::default()
            })
        })
}

pub(crate) fn guild_id(doc: &crate::player::document::PlayerDocument) -> Option<u32> {
    if !matches!(
        doc.guild_membership,
        crate::player::document::Membership::Joined
    ) {
        return None;
    }
    doc.guild.as_ref().map(|guild| guild.id).or_else(|| {
        let info = proto::Sc60000::decode(doc.guild_info.as_deref()?).ok()?;
        (info.guild.base.id != 0).then_some(info.guild.base.id)
    })
}

pub(crate) fn encode_saved(info: &proto::Sc60000, original: Option<&[u8]>) -> Vec<u8> {
    use crate::wire::WireMessage;
    let encoded = info.encode_to_vec();
    let expansion = original
        .and_then(WireMessage::parse)
        .and_then(|wire| WireMessage::parse(wire.length_delimited(1)?))
        .and_then(|guild| guild.length_delimited(4).map(<[u8]>::to_vec));
    if let Some(expansion) = expansion
        && let Some(mut wire) = WireMessage::parse(&encoded)
        && let Some(mut guild) = wire.length_delimited(1).and_then(WireMessage::parse)
    {
        guild.set_length_delimited(4, expansion);
        wire.set_length_delimited(1, guild.encode());
        return wire.encode();
    }
    encoded
}

pub(crate) fn member_liveness(doc: &crate::player::document::PlayerDocument) -> u32 {
    let base = doc
        .guild_info
        .as_deref()
        .and_then(|bytes| {
            proto::Sc60000::decode(bytes)
                .ok()?
                .guild
                .member
                .into_iter()
                .find(|member| member.id == doc.commander_id)
                .map(|member| member.liveness)
        })
        .unwrap_or_default();
    base.saturating_add(
        doc.guild_logistics
            .as_ref()
            .map_or(0, |logistics| logistics.liveness),
    )
    .saturating_add(
        doc.guild_requests
            .as_ref()
            .map_or(0, |requests| requests.member_liveness),
    )
}

pub(crate) fn commander_name(
    ctx: &Ctx<'_>,
    doc: &crate::player::document::PlayerDocument,
) -> String {
    doc.commander
        .as_ref()
        .and_then(|state| state.name.clone())
        .or_else(|| {
            ctx.snapshot.and_then(|snapshot| {
                let profile = proto::Sc11003::decode(snapshot.payload(11003)?).ok()?;
                (profile.id == doc.commander_id).then_some(profile.name)
            })
        })
        .or_else(|| doc.guild.as_ref().map(|guild| guild.commander_name.clone()))
        .or_else(|| {
            doc.guild_info.as_deref().and_then(|bytes| {
                proto::Sc60000::decode(bytes)
                    .ok()?
                    .guild
                    .member
                    .into_iter()
                    .find(|member| member.id == doc.commander_id)
                    .map(|member| member.name)
            })
        })
        .unwrap_or_default()
}
