use crate::{
    inventory::ledger::{Drop, DropKind, Inventory},
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{Cs26002, Dropinfo, Sc26003},
};

const PICTURE_GOLD_REWARD: u32 = 1000;

pub struct Achieve;
impl Packet for Achieve {
    const REQUEST: u16 = 26002;
    const RESPONSE: u16 = 26003;
    type Request = Cs26002;
    type Response = Sc26003;
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, request: Cs26002) -> Option<Sc26003> {
    if request.id == 0 || request.act_id == 0 {
        return Some(Sc26003 {
            result: 1,
            drop_list: Vec::new(),
        });
    }
    let inventory =
        Inventory::from_login(ctx.snapshot?.payload(11003)?, ctx.snapshot?.payload(15001)?)?;
    let key = (u64::from(request.act_id) << 32) | u64::from(request.id);
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        if doc.coloring_awards.contains(&key) {
            return Err(());
        }
        let base = doc.inventory.clone().unwrap_or_default();
        let ledger = inventory
            .grant(
                &base,
                &[Drop {
                    kind: DropKind::Resource,
                    id: 1,
                    count: u64::from(PICTURE_GOLD_REWARD),
                }],
            )
            .map_err(|_| ())?;
        doc.inventory = Some(ledger);
        doc.coloring_awards.insert(key);
        Ok(())
    })?;
    Some(match result {
        Ok(()) => Sc26003 {
            result: 0,
            drop_list: vec![Dropinfo {
                r#type: 1,
                id: 1,
                number: PICTURE_GOLD_REWARD,
            }],
        },
        Err(_) => Sc26003 {
            result: 1,
            drop_list: Vec::new(),
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reward_is_a_single_gold_drop() {
        assert_eq!(PICTURE_GOLD_REWARD, 1000);
        assert_eq!(Achieve::REQUEST, 26002);
        assert_eq!(Achieve::RESPONSE, 26003);
    }
}
