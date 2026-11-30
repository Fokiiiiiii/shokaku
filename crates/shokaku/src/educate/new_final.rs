use crate::{packet::Packet, proto};
use prost::Message;

const INVALID: u32 = 1;
const PRIORITY_ENTRY_UPGRADE: u32 = 101;
const SYSTEM_TALENT: u32 = 2;
const SYSTEM_CHOOSE: u32 = 10;

include!("new_entry_data.rs");

pub struct UpgradeEntry;
impl Packet for UpgradeEntry {
    const REQUEST: u16 = 29122;
    const RESPONSE: u16 = 29123;
    type Request = proto::Cs29122;
    type Response = proto::Sc29123;
}

pub struct GiveUpEntryUpgrade;
impl Packet for GiveUpEntryUpgrade {
    const REQUEST: u16 = 29124;
    const RESPONSE: u16 = 29125;
    type Request = proto::Cs29124;
    type Response = proto::Sc29125;
}

pub struct GetChoose;
impl Packet for GetChoose {
    const REQUEST: u16 = 29126;
    const RESPONSE: u16 = 29127;
    type Request = proto::Cs29126;
    type Response = proto::Sc29127;
}

fn empty_drops() -> proto::Tbdrops {
    proto::Tbdrops {
        base_drop: Vec::new(),
        benefit_drop: Vec::new(),
        display: proto::Tbdisplay::default(),
    }
}

fn decode_tb(
    character: &crate::educate::new_lifecycle::NewEducateCharacter,
) -> Option<proto::Tbinfo> {
    proto::Tbinfo::decode(character.tb.as_slice())
        .ok()
        .filter(|tb| tb.id != 0 && tb.round.round != 0 && tb.fsm.cache.len() == 1)
}

fn set_tb(character: &mut crate::educate::new_lifecycle::NewEducateCharacter, tb: &proto::Tbinfo) {
    character.tb = tb.encode_to_vec();
}

pub fn upgrade_entry(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29122,
) -> Option<proto::Sc29123> {
    let mut drop = empty_drops();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        let mut tb = decode_tb(character).ok_or(())?;
        if tb
            .fsm
            .priority_fsm
            .first()
            .is_none_or(|state| state.system_no != PRIORITY_ENTRY_UPGRADE)
        {
            return Err(());
        }
        let Some((_, upgraded)) = ENTRY_UPGRADES
            .iter()
            .find(|(entry, _)| *entry == request.affixid)
        else {
            return Err(());
        };
        let Some(active) = tb
            .benefit
            .actives
            .iter_mut()
            .find(|active| active.id == request.affixid)
        else {
            return Err(());
        };
        active.id = *upgraded;
        tb.fsm.priority_fsm.remove(0);
        drop = proto::Tbdrops {
            base_drop: vec![
                proto::Tbdrop {
                    r#type: 4,
                    id: request.affixid,
                    number: -1,
                },
                proto::Tbdrop {
                    r#type: 4,
                    id: *upgraded,
                    number: 1,
                },
            ],
            ..empty_drops()
        };
        super::new_choices::record_benefit(character, *upgraded)?;
        set_tb(character, &tb);
        Ok::<_, ()>(())
    })?;
    Some(proto::Sc29123 {
        result: if result.is_ok() { 0 } else { INVALID },
        drop,
    })
}

pub fn give_up_entry_upgrade(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29124,
) -> Option<proto::Sc29125> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        let mut tb = decode_tb(character).ok_or(())?;
        if tb
            .fsm
            .priority_fsm
            .first()
            .is_none_or(|state| state.system_no != PRIORITY_ENTRY_UPGRADE)
        {
            return Err(());
        }
        tb.fsm.priority_fsm.remove(0);
        set_tb(character, &tb);
        Ok::<_, ()>(())
    })?;
    Some(proto::Sc29125 {
        result: if result.is_ok() { 0 } else { INVALID },
    })
}

pub fn get_choose(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29126,
) -> Option<proto::Sc29127> {
    let mut fsm = None;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        let mut tb = decode_tb(character).ok_or(())?;
        if !matches!(tb.fsm.system_no, SYSTEM_TALENT | SYSTEM_CHOOSE) || tb.fsm.current_node != 0 {
            return Err(());
        }
        if tb.fsm.system_no == SYSTEM_TALENT
            && tb.round.in_temp == 0
            && ctx
                .gamedata
                .and_then(|data| super::new_rules::round(data, &tb))
                .and_then(|row| row["tarot_select"].as_array())
                .is_some_and(|pools| !pools.is_empty())
        {
            super::new_choices::initial_tarot_choice(&mut tb).ok_or(())?;
        }
        tb.fsm.system_no = SYSTEM_CHOOSE;
        fsm = Some(tb.fsm.clone());
        set_tb(character, &tb);
        Ok::<_, ()>(())
    })?;
    Some(proto::Sc29127 {
        result: if result.is_ok() { 0 } else { INVALID },
        fsm,
    })
}
