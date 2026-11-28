use crate::{
    inventory::ledger::{Cost, DropKind, Inventory},
    login::roster::Roster,
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{Cs12032, Sc12033, Shipinfo},
};
use prost::Message;

const RING: u32 = 15006;
const TIARA: u32 = 15011;
const IDOL_LINK: u32 = 107;
const REQUIRED_INTIMACY: u32 = 10000;

pub struct Oath;
impl Packet for Oath {
    const REQUEST: u16 = 12032;
    const RESPONSE: u16 = 12033;
    type Request = Cs12032;
    type Response = Sc12033;
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, request: Cs12032) -> Option<Sc12033> {
    let result = (|| {
        let snapshot = ctx.snapshot?;
        let state = ctx.player_state?;
        let inventory = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
        state.write(Some(commander.0), |doc| {
            let roster = Roster::new(snapshot, ctx.grant, doc);
            let view = roster.ship(request.ship_id).ok_or(())?;
            let bytes = roster.ship_bytes(request.ship_id).ok_or(())?;
            let ship = Shipinfo::decode(bytes.as_slice()).map_err(|_| ())?;
            let existing = doc
                .ship_oaths
                .get(&ship.id)
                .copied()
                .unwrap_or(ship.propose);
            let time = if existing != 0 {
                existing
            } else {
                if view.intimacy < REQUIRED_INTIMACY {
                    return Err(());
                }
                let nationality = ctx
                    .gamedata
                    .and_then(|data| data.ship_statistics(ship.template_id))
                    .map_or(0, |row| row.nationality);
                let ring = if nationality == IDOL_LINK {
                    TIARA
                } else {
                    RING
                };
                let ledger = inventory
                    .spend(
                        &doc.inventory.clone().unwrap_or_default(),
                        &[Cost {
                            kind: DropKind::Item,
                            id: ring,
                            count: 1,
                        }],
                    )
                    .map_err(|_| ())?;
                let time = ctx.clock.unix_seconds().max(1);
                doc.inventory = Some(ledger);
                doc.ship_oaths.insert(ship.id, time);
                doc.ship_locks.insert(ship.id, true);
                time
            };
            let group = ctx
                .gamedata
                .and_then(|data| data.ship_template(ship.template_id))
                .map_or(ship.template_id / 10, |row| row.group_type);
            if group != 0 {
                doc.oath_groups.insert(group);
            }
            doc.oath_ship = Some(ship.id);
            Ok::<_, ()>(time)
        })
    })();
    let time = result.and_then(Result::ok).unwrap_or(0);
    Some(Sc12033 {
        result: u32::from(time == 0),
        time,
    })
}
