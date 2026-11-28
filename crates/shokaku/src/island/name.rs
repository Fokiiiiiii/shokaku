use crate::proto::{Cs21004, Sc21005, Sc21201};
use prost::Message;

pub struct IslandName;

impl crate::packet::Packet for IslandName {
    const REQUEST: u16 = 21004;
    const RESPONSE: u16 = 21005;
    type Request = Cs21004;
    type Response = Sc21005;
}

fn valid_name(name: &str) -> bool {
    (1..=18).contains(&name.chars().count())
        && !name.chars().any(char::is_control)
        && name.trim() == name
}

pub fn route(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: Cs21004,
) -> Option<Sc21005> {
    if !matches!(request.r#type, 1 | 2) || !valid_name(&request.name) {
        return Some(Sc21005 { ret: 1 });
    }
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut snapshot = match &doc.island {
            Some(saved) => Sc21201::decode(saved.snapshot.as_slice()).map_err(|_| ())?,
            None => crate::island::snapshot::initial(commander.0, ctx.gamedata),
        };
        if request.r#type == 2 && !snapshot.island.public_data.name.is_empty() {
            return Err(());
        }
        snapshot.island.public_data.name = request.name;
        let saved = crate::island::snapshot::IslandState {
            snapshot: snapshot.encode_to_vec(),
        };
        if !saved.valid(commander.0) {
            return Err(());
        }
        doc.island = Some(saved);
        Ok(())
    })?;
    Some(Sc21005 {
        ret: u32::from(result.is_err()),
    })
}

#[cfg(test)]
mod tests {
    use super::valid_name;

    #[test]
    fn island_name_validates_length_and_control_characters() {
        assert!(valid_name("島"));
        assert!(valid_name(&"島".repeat(18)));
        assert!(!valid_name(""));
        assert!(!valid_name(&"島".repeat(19)));
        assert!(!valid_name("a\nb"));
    }
}
