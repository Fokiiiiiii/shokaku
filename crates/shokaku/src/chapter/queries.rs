use crate::{network::router::Commander, packet::Packet, proto::*};

pub struct ChapterDropShips;
impl Packet for ChapterDropShips {
    const REQUEST: u16 = 13109;
    const RESPONSE: u16 = 13110;
    type Request = Cs13109;
    type Response = Sc13110;
}

pub struct EscortInfo;
impl Packet for EscortInfo {
    const REQUEST: u16 = 13301;
    const RESPONSE: u16 = 13302;
    type Request = Cs13301;
    type Response = Sc13302;
}

pub struct RemasterActivation;
impl Packet for RemasterActivation {
    const REQUEST: u16 = 13501;
    const RESPONSE: u16 = 13502;
    type Request = Cs13501;
    type Response = Sc13502;
}

pub struct RemasterInfo;
impl Packet for RemasterInfo {
    const REQUEST: u16 = 13505;
    const RESPONSE: u16 = 13506;
    type Request = Cs13505;
    type Response = Sc13506;
}

pub fn chapter_drop_ships(
    _ctx: &crate::network::router::Ctx<'_>,
    _commander: Commander,
    _request: Cs13109,
) -> Option<Sc13110> {
    Some(Sc13110::default())
}

pub fn escort_info(
    _ctx: &crate::network::router::Ctx<'_>,
    _commander: Commander,
    _request: Cs13301,
) -> Option<Sc13302> {
    Some(Sc13302::default())
}

pub fn remaster_activation(
    _ctx: &crate::network::router::Ctx<'_>,
    _commander: Commander,
    _request: Cs13501,
) -> Option<Sc13502> {
    Some(Sc13502 { result: 0 })
}

pub fn remaster_info(
    _ctx: &crate::network::router::Ctx<'_>,
    _commander: Commander,
    _request: Cs13505,
) -> Option<Sc13506> {
    Some(Sc13506::default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use prost::Message;

    #[test]
    fn query_replies_are_empty_success_payloads() {
        let clock = crate::network::router::FixedClock(0);
        let ctx = crate::network::router::Ctx {
            player_state: None,
            grant: None,
            snapshot: None,
            gamedata: None,
            clock: &clock,
        };
        assert!(
            Sc13110::decode(
                chapter_drop_ships(&ctx, Commander(1), Cs13109 { id: 1 })
                    .unwrap()
                    .encode_to_vec()
                    .as_slice()
            )
            .unwrap()
            .drop_ship_list
            .is_empty()
        );
        assert!(
            Sc13302::decode(
                escort_info(&ctx, Commander(1), Cs13301 { r#type: 0 })
                    .unwrap()
                    .encode_to_vec()
                    .as_slice()
            )
            .unwrap()
            .escort_info
            .is_empty()
        );
        assert_eq!(
            remaster_activation(&ctx, Commander(1), Cs13501 { active_id: 1 })
                .unwrap()
                .result,
            0
        );
        assert!(
            Sc13506::decode(
                remaster_info(&ctx, Commander(1), Cs13505 { r#type: 0 })
                    .unwrap()
                    .encode_to_vec()
                    .as_slice()
            )
            .unwrap()
            .remap_count_list
            .is_empty()
        );
    }
}
