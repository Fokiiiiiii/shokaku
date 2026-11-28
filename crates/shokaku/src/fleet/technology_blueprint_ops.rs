use crate::{
    inventory::ledger::{Cost, DropKind, Inventory},
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{
        Cs63202, Cs63204, Cs63206, Cs63208, Sc63203, Sc63205, Sc63207, Sc63209, Shipinfo,
        StrengthInfo,
    },
};
use prost::Message;

const INVALID: u32 = 1;
const MAX_BLUEPRINT_STATE_BYTES: usize = 131_072;
const DEFAULT_BLUEPRINT_ITEM_ID: u32 = 42_001;
const DEFAULT_BLUEPRINT_ITEM_EXP: u32 = 1;

pub struct FinishBlueprint;
impl Packet for FinishBlueprint {
    const REQUEST: u16 = 63202;
    const RESPONSE: u16 = 63203;
    type Request = Cs63202;
    type Response = Sc63203;
}

pub struct DevelopBlueprint;
impl Packet for DevelopBlueprint {
    const REQUEST: u16 = 63204;
    const RESPONSE: u16 = 63205;
    type Request = Cs63204;
    type Response = Sc63205;
}

pub struct StopBlueprint;
impl Packet for StopBlueprint {
    const REQUEST: u16 = 63206;
    const RESPONSE: u16 = 63207;
    type Request = Cs63206;
    type Response = Sc63207;
}

pub struct BlueprintCompat;
impl Packet for BlueprintCompat {
    const REQUEST: u16 = 63208;
    const RESPONSE: u16 = 63209;
    type Request = Cs63208;
    type Response = Sc63209;
}

pub fn finish(ctx: &Ctx<'_>, commander: Commander, req: Cs63202) -> Option<Sc63203> {
    let data = ctx.gamedata?;
    let state = ctx.player_state?;
    let group = req.blueprint_id;
    if !data.is_blueprint(group) || data.ship_group(group).is_none() {
        return Some(Sc63203 {
            result: INVALID,
            ship: None,
        });
    }
    let result = state.write(Some(commander.0), |doc| {
        let research = doc.technology_research.get_or_insert_with(Default::default);
        if research.blueprint_id != req.blueprint_id
            || research.blueprint_started_at == 0
            || research.blueprint_ship.is_some()
        {
            return Err(());
        }
        let existing_max = ctx.snapshot.map_or(0, |snapshot| {
            snapshot.owned_ship_ids().iter().copied().max().unwrap_or(0)
        });
        let grant_max = ctx.grant.map_or(0, |grant| {
            grant.ships.iter().map(|ship| ship.id).max().unwrap_or(0)
        });
        let id = existing_max.max(grant_max).saturating_add(1).max(1);
        let mut config = crate::ship::grant::GrantConfig::default();
        config.ships.mode = crate::ship::grant::ShipMode::Groups;
        config.ships.groups = vec![group];
        config.level = crate::ship::grant::Maximum::Value(1);
        config.intimacy = crate::ship::grant::Maximum::Value(0);
        config.oath = false;
        config.retrofit = crate::ship::grant::Retrofit::None;
        config.strength = crate::ship::grant::Retrofit::None;
        config.id_offset = id.saturating_sub(group);
        config.create_time = ctx.clock.unix_seconds();
        let mut ship = crate::ship::grant::build(data, &config)
            .map_err(|_| ())?
            .ships
            .into_iter()
            .next()
            .ok_or(())?;
        ship.id = id;
        ship.strength_list = vec![StrengthInfo { id: 0, exp: 0 }];
        let encoded = ship.encode_to_vec();
        if encoded.len() > MAX_BLUEPRINT_STATE_BYTES {
            return Err(());
        }
        research.blueprint_ship = Some(encoded);
        research.blueprint_started_at = 0;
        research.blueprint_level = 0;
        research.blueprint_exp = 0;
        Ok(ship)
    })?;
    Some(match result {
        Ok(ship) => Sc63203 {
            result: 0,
            ship: Some(ship),
        },
        Err(_) => Sc63203 {
            result: INVALID,
            ship: None,
        },
    })
}

pub fn develop(ctx: &Ctx<'_>, commander: Commander, req: Cs63204) -> Option<Sc63205> {
    let snapshot = ctx.snapshot?;
    let data = ctx.gamedata?;
    let resources = &snapshot.frame(11003)?.payload;
    let items = &snapshot.frame(15001)?.payload;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let research = doc.technology_research.as_mut().ok_or(())?;
        let ship_bytes = research.blueprint_ship.as_ref().ok_or(())?;
        let mut ship = Shipinfo::decode(ship_bytes.as_slice()).map_err(|_| ())?;
        if req.count == 0 || ship.id != req.ship_id {
            return Err(());
        }
        let group = data.ship_template(ship.template_id).ok_or(())?.group_type;
        if !data.is_blueprint(group) {
            return Err(());
        }
        let (item_id, configured_exp) = data
            .blueprint_item(ship.template_id)
            .unwrap_or((DEFAULT_BLUEPRINT_ITEM_ID, DEFAULT_BLUEPRINT_ITEM_EXP));
        let item_exp = configured_exp.max(1);
        let exp_add = req.count.checked_mul(item_exp).ok_or(())?;
        let inventory = Inventory::from_login(resources, items).ok_or(())?;
        let ledger = doc.inventory.get_or_insert_with(Default::default);
        *ledger = inventory
            .spend(
                ledger,
                &[Cost {
                    kind: DropKind::Item,
                    id: item_id,
                    count: u64::from(req.count),
                }],
            )
            .map_err(|_| ())?;
        let max_level = data.blueprint_max_level(ship.template_id).ok_or(())?;
        let max_fate = data.blueprint_max_fate_level(ship.template_id).ok_or(())?;
        let max_total = max_level.saturating_add(max_fate);
        let mut level = research.blueprint_level.min(max_total);
        let mut exp = research.blueprint_exp.saturating_add(exp_add);
        while level < max_total {
            let need = data
                .blueprint_level_exp(ship.template_id, level)
                .unwrap_or(0);
            if need == 0 || exp < need {
                break;
            }
            exp -= need;
            level += 1;
        }
        if level == max_total {
            exp = 0;
        }
        research.blueprint_level = level;
        research.blueprint_exp = exp;
        ship.strength_list = vec![StrengthInfo { id: level, exp }];
        research.blueprint_ship = Some(ship.encode_to_vec());
        Ok(())
    })?;
    Some(Sc63205 {
        result: if result.is_ok() { 0 } else { INVALID },
    })
}

pub fn stop(ctx: &Ctx<'_>, commander: Commander, req: Cs63206) -> Option<Sc63207> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let research = doc.technology_research.as_mut().ok_or(())?;
        if research.blueprint_id != req.blueprint_id
            || research.blueprint_started_at == 0
            || research.blueprint_ship.is_some()
        {
            return Err(());
        }
        research.blueprint_id = 0;
        research.blueprint_started_at = 0;
        Ok(())
    })?;
    Some(Sc63207 {
        result: if result.is_ok() { 0 } else { INVALID },
    })
}

pub fn compat(ctx: &Ctx<'_>, _commander: Commander, req: Cs63208) -> Option<Sc63209> {
    let valid = ctx.gamedata.is_some_and(|data| {
        data.ship_template(req.blueprint_id)
            .is_some_and(|template| data.is_blueprint(template.group_type))
    });
    Some(Sc63209 {
        result: if valid { 0 } else { INVALID },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_blueprint_ship_survives_projection_and_restart_state() {
        let ship = Shipinfo {
            id: 77,
            template_id: 900302,
            strength_list: vec![StrengthInfo { id: 4, exp: 19 }],
            ..Default::default()
        };
        let saved = crate::fleet::technology_start::TechnologyResearchState {
            blueprint_id: 49905,
            blueprint_ship: Some(ship.encode_to_vec()),
            blueprint_level: 4,
            blueprint_exp: 19,
            ..Default::default()
        };
        assert!(saved.valid());
        let encoded = serde_json::to_vec(&saved).unwrap();
        let restored: crate::fleet::technology_start::TechnologyResearchState =
            serde_json::from_slice(&encoded).unwrap();
        let projection =
            crate::fleet::technology_queue_blueprint::blueprint_projection(&restored).unwrap();
        assert_eq!(projection.ship_id, 77);
        assert_eq!(projection.blue_print_level, 4);
        assert_eq!(projection.exp, 19);
        let ship = Shipinfo::decode(restored.blueprint_ship.unwrap().as_slice()).unwrap();
        assert_eq!(ship.strength_list[0].id, 4);
    }
}
