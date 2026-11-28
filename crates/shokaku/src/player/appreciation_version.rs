use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::Cs15300,
};

const MAX_VERSION_BYTES: usize = 1024;

pub struct Version;
impl Packet for Version {
    const REQUEST: u16 = 15300;
    const RESPONSE: u16 = 0;
    type Request = Cs15300;
    type Response = Cs15300;
}

pub fn valid(version: &str) -> bool {
    version.len() <= MAX_VERSION_BYTES
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, request: Option<Cs15300>) {
    let Some(request) = request else { return };
    if request.r#type != 0 || !valid(&request.ver_str) {
        return;
    }
    if let Some(state) = ctx.player_state {
        let _ = state.write(Some(commander.0), |doc| {
            doc.appreciation_version = Some(request.ver_str);
            Ok::<_, ()>(())
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_size_limit_is_checked_in_bytes() {
        assert!(valid(&"x".repeat(MAX_VERSION_BYTES)));
        assert!(!valid(&"x".repeat(MAX_VERSION_BYTES + 1)));
    }
}
