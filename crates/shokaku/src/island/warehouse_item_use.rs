use super::snapshot_transaction::transact;

use crate::network::router::{Commander, Ctx};
use crate::proto::*;
pub struct UseItem;
impl crate::packet::Packet for UseItem {
    const REQUEST: u16 = 21026;
    const RESPONSE: u16 = 21027;
    type Request = Cs21026;
    type Response = Sc21027;
}
pub fn use_item(ctx: &Ctx<'_>, commander: Commander, request: Cs21026) -> Option<Sc21027> {
    let result = transact(ctx, commander, |snapshot, config, _, _, _| {
        if request.count == 0 || config.items.get(&request.id)?.usage != "usage_island_gift" {
            return None;
        }
        let items = &mut snapshot.island.private_data.as_mut()?.item_list;
        let index = items.iter().position(|entry| entry.id == request.id)?;
        let remaining = items[index].num.checked_sub(request.count)?;
        if remaining == 0 {
            items.remove(index);
        } else {
            items[index].num = remaining;
        }
        Some(())
    });
    Some(Sc21027 {
        result: u32::from(!matches!(result, Some(Ok(())))),
        drop_list: Vec::new(),
        ship_list: Vec::new(),
    })
}
