use crate::{packet::Packet, proto};

pub struct Request;
impl Packet for Request {
    const REQUEST: u16 = 12_301;
    const RESPONSE: u16 = 12_302;
    type Request = proto::Cs12301;
    type Response = proto::Sc12302;
}

pub fn route(
    _ctx: &crate::router::Ctx<'_>,
    _commander: crate::router::Commander,
    request: proto::Cs12301,
) -> Option<proto::Sc12302> {
    Some(proto::Sc12302 {
        ship_list: (0..request.id_list.len())
            .map(|_| proto::Shipinfo::default())
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absent_assist_ships_return_one_empty_entry_per_commander() {
        let response = route(
            &crate::router::Ctx {
                player_state: None,
                grant: None,
                snapshot: None,
                gamedata: None,
                clock: &crate::router::FixedClock(0),
            },
            crate::router::Commander(1),
            proto::Cs12301 {
                r#type: 0,
                id_list: vec![5, 6],
            },
        )
        .unwrap();
        assert_eq!(response.ship_list.len(), 2);
    }
}
