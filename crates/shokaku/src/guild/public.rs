use crate::{packet::Packet, proto};

pub(super) const PUBLIC_TECHNOLOGIES: [u32; 5] = [2030, 3030, 4009, 5009, 6012];

pub struct PublicGuildTechnology;

impl Packet for PublicGuildTechnology {
    const REQUEST: u16 = 62100;
    const RESPONSE: u16 = 62101;
    type Request = proto::Cs62100;
    type Response = proto::Sc62101;
}

pub fn route(
    _: &crate::network::router::Ctx<'_>,
    _: crate::network::router::Commander,
    request: proto::Cs62100,
) -> Option<proto::Sc62101> {
    if request.r#type != 0 {
        return None;
    }
    Some(proto::Sc62101 {
        technologys: PUBLIC_TECHNOLOGIES
            .into_iter()
            .map(|id| proto::GuildTechnology {
                id,
                state: 0,
                progress: 0,
            })
            .collect(),
    })
}
