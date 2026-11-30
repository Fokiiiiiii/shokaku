use super::child_state::{INVALID, decode_child, store_result};
use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{ChildPolaroid, Cs27049, Sc27050},
};
use prost::Message;

const COLLECTION_ENDING: u32 = 1;
const COLLECTION_MEMORY: u32 = 2;
const COLLECTION_POLAROID: u32 = 3;
const ENDING_IDS: &[u32] = &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
const MEMORY_IDS: &[u32] = &[
    101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119,
    120, 121, 122, 123, 124, 125,
];
const COLLECTION_PRICE_RULES: &[(u32, u32, u32, u32)] = &[
    (COLLECTION_ENDING, 2000, 0, 2000),
    (COLLECTION_MEMORY, 2000, 0, 2000),
    (COLLECTION_POLAROID, 1000, 0, 1000),
];
const POLAROID_GROUPS: &[(u32, &[u32])] = &[
    (101, &[1, 2]),
    (102, &[3, 4]),
    (103, &[5, 6, 7]),
    (104, &[8, 9, 10]),
    (105, &[11, 12, 13]),
    (106, &[14]),
    (107, &[15]),
    (108, &[16, 17, 18]),
    (109, &[19, 20]),
    (110, &[21, 22]),
    (111, &[23, 24, 25]),
    (112, &[26, 27]),
    (113, &[28, 29, 30]),
    (114, &[31, 32, 33]),
    (115, &[34, 35, 36]),
    (116, &[37, 38]),
    (117, &[39, 40, 41, 42, 43]),
    (118, &[44]),
    (119, &[45]),
    (120, &[46]),
    (121, &[47, 48, 49]),
    (122, &[50]),
    (123, &[51, 52, 53]),
    (124, &[54, 55, 56]),
    (125, &[57, 58, 59]),
    (126, &[60, 61, 62]),
    (127, &[63, 64]),
    (128, &[65, 66, 67, 68, 69]),
    (129, &[70, 71, 72, 73, 74, 75]),
    (130, &[76, 77, 78, 79, 80]),
    (131, &[81, 82, 83, 84, 85]),
    (132, &[86, 87]),
    (133, &[88, 89, 90]),
    (134, &[91, 92, 93]),
    (135, &[94, 95, 96]),
    (136, &[97]),
    (137, &[98, 99, 100]),
    (138, &[101, 102, 103]),
    (139, &[104]),
    (140, &[105]),
    (141, &[106]),
    (142, &[107]),
    (143, &[108, 109, 110]),
    (144, &[111, 112, 113, 114, 115]),
    (145, &[116, 117]),
    (146, &[118, 119]),
    (147, &[120, 121, 122]),
    (148, &[123]),
    (149, &[124, 125]),
    (150, &[126, 127, 128]),
    (151, &[129]),
    (152, &[130]),
    (153, &[131]),
    (154, &[132]),
    (155, &[133]),
    (156, &[134]),
    (157, &[135]),
    (158, &[136]),
    (159, &[137, 138, 139]),
    (160, &[140, 141, 142, 143]),
    (161, &[144, 145, 146]),
    (162, &[147, 148, 149]),
    (163, &[150, 151, 152]),
    (164, &[153, 154, 155]),
    (165, &[156]),
    (166, &[157, 158, 159]),
    (167, &[160]),
    (168, &[161]),
    (169, &[162, 163, 164]),
    (170, &[165, 166, 167]),
];
pub struct BuyCollect;
impl Packet for BuyCollect {
    const REQUEST: u16 = 27049;
    const RESPONSE: u16 = 27050;
    type Request = Cs27049;
    type Response = Sc27050;
}
pub fn buy_collect(ctx: &Ctx<'_>, commander: Commander, request: Cs27049) -> Option<Sc27050> {
    let snapshot = ctx.snapshot?;
    let inventory = crate::inventory::ledger::Inventory::from_login(
        snapshot.payload(11003)?,
        snapshot.payload(15001)?,
    )?;
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        let mut child = decode_child(document.educate.as_deref())?;
        if child.new_game_plus_count <= 1 {
            return Err(INVALID);
        }
        let Some((_, base_price, add_price, max_price)) = COLLECTION_PRICE_RULES
            .iter()
            .find(|(collection_type, _, _, _)| *collection_type == request.r#type)
        else {
            return Err(INVALID);
        };
        let (count, price) = match request.r#type {
            COLLECTION_ENDING if ENDING_IDS.contains(&request.ids) => {
                if child.realized_wish.contains(&request.ids)
                    || document
                        .educate_endings
                        .as_ref()
                        .is_some_and(|endings| endings.unlocked.contains(&request.ids))
                {
                    return Err(INVALID);
                }
                let count = child.ending_buy_count;
                (count, *base_price)
            }
            COLLECTION_MEMORY if MEMORY_IDS.contains(&request.ids) => {
                if child.memorys.contains(&request.ids) {
                    return Err(INVALID);
                }
                let count = child.memory_buy_count;
                (count, *base_price)
            }
            COLLECTION_POLAROID => {
                if !POLAROID_GROUPS
                    .iter()
                    .any(|(_, ids)| ids.contains(&request.ids))
                {
                    return Err(INVALID);
                }
                if child
                    .polaroids
                    .iter()
                    .any(|polaroid| polaroid.id == request.ids)
                {
                    return Err(INVALID);
                }
                let count = child.polaroid_buy_count;
                (count, *base_price)
            }
            _ => return Err(INVALID),
        };
        let price = price
            .saturating_add(count.saturating_mul(*add_price))
            .min(*max_price);
        let ledger = document.inventory.clone().unwrap_or_default();
        let ledger = inventory
            .spend(
                &ledger,
                &[crate::inventory::ledger::Cost {
                    kind: crate::inventory::ledger::DropKind::Resource,
                    id: 1,
                    count: u64::from(price),
                }],
            )
            .map_err(|_| INVALID)?;
        match request.r#type {
            COLLECTION_ENDING => {
                super::preserve_legacy_endings(document, std::mem::take(&mut child.realized_wish));
                document
                    .educate_endings
                    .get_or_insert_with(Default::default)
                    .unlocked
                    .insert(request.ids);
                child.ending_buy_count = child.ending_buy_count.saturating_add(1);
            }
            COLLECTION_MEMORY => {
                child.memorys.push(request.ids);
                child.memory_buy_count = child.memory_buy_count.saturating_add(1);
            }
            COLLECTION_POLAROID => {
                let ids = POLAROID_GROUPS
                    .iter()
                    .find(|(_, ids)| ids.contains(&request.ids))
                    .map(|(_, ids)| *ids)
                    .ok_or(INVALID)?;
                let existing_ids = child
                    .polaroids
                    .iter()
                    .map(|polaroid| polaroid.id)
                    .collect::<Vec<_>>();
                child
                    .polaroids
                    .extend(
                        ids.iter()
                            .filter(|id| !existing_ids.contains(id))
                            .map(|id| ChildPolaroid {
                                id: *id,
                                time: child.cur_time.clone(),
                            }),
                    );
                child.polaroid_buy_count = child.polaroid_buy_count.saturating_add(1);
            }
            _ => return Err(INVALID),
        }
        document.educate = Some(child.encode_to_vec());
        document.inventory = Some(ledger);
        Ok(())
    })?;
    Some(Sc27050 {
        result: store_result(result),
    })
}
