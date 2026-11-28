use crate::{
    meowfficer::overview::{self as meowfficer, COMMANDER_PRESET_COUNT},
    network::router::{Commander, Ctx, Reply},
    player::document::{MeowfficerPreset, MeowfficerState},
    proto::{
        Commandersinfo, Cs25006, Cs25020, Cs25022, Cs25024, Sc25001, Sc25007, Sc25021, Sc25023,
        Sc25025,
    },
    wire::{WireField, WireMessage, WireValue},
};
use prost::Message;
use std::collections::BTreeSet;

const CAT_RENAME_COOLDOWN: u32 = 86400;
const PRESET_RENAME_COOLDOWN: u32 = 60;
const SLOTS: usize = 2;

fn initial(ctx: &Ctx<'_>) -> Option<MeowfficerState> {
    Some(crate::meowfficer::build::initial_state(
        Sc25001::decode(ctx.snapshot?.payload(25001)?).ok()?,
    ))
}

fn valid_name(name: &str, max: usize) -> bool {
    !name.trim().is_empty() && name.chars().count() <= max && !name.chars().any(char::is_control)
}

fn preset(state: &mut MeowfficerState, id: u32) -> Result<&mut MeowfficerPreset, ()> {
    if id == 0 || id as usize > COMMANDER_PRESET_COUNT {
        return Err(());
    }
    if let Some(index) = state.presets.iter().position(|p| p.id == id) {
        return Ok(&mut state.presets[index]);
    }
    state.presets.push(MeowfficerPreset {
        id,
        ..Default::default()
    });
    state.presets.last_mut().ok_or(())
}

fn set_preset(state: &mut MeowfficerState, id: u32, items: &[Commandersinfo]) -> Result<(), ()> {
    let mut ids = vec![0; SLOTS];
    let mut positions = BTreeSet::new();
    let mut cats = BTreeSet::new();
    for item in items {
        if item.pos == 0
            || item.pos as usize > SLOTS
            || !positions.insert(item.pos)
            || (item.id != 0 && (!state.commanders.contains_key(&item.id) || !cats.insert(item.id)))
        {
            return Err(());
        }
        ids[item.pos as usize - 1] = item.id;
    }
    if cats.is_empty() {
        return Err(());
    }
    preset(state, id)?.commander_ids = ids;
    Ok(())
}

pub fn preset_route(ctx: &Ctx<'_>, commander: Commander, req: Cs25022) -> Option<Sc25023> {
    let base = initial(ctx)?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc.meowfficer.clone().unwrap_or(base);
        set_preset(&mut state, req.id, &req.commandersid)?;
        doc.meowfficer = Some(state);
        Ok::<_, ()>(())
    })?;
    Some(Sc25023 {
        result: u32::from(result.is_err()),
    })
}

pub fn preset_rename_route(ctx: &Ctx<'_>, commander: Commander, req: Cs25024) -> Option<Sc25025> {
    let base = initial(ctx)?;
    let now = ctx.clock.unix_seconds();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        if !valid_name(&req.name, 12) {
            return Err(());
        }
        let mut state = doc.meowfficer.clone().unwrap_or(base);
        let entry = preset(&mut state, req.id)?;
        if entry.name == req.name
            || (entry.renamed_at != 0
                && now < entry.renamed_at.saturating_add(PRESET_RENAME_COOLDOWN))
        {
            return Err(());
        }
        entry.name = req.name;
        entry.renamed_at = now;
        doc.meowfficer = Some(state);
        Ok::<_, ()>(())
    })?;
    Some(Sc25025 {
        result: u32::from(result.is_err()),
    })
}

pub fn rename_route(ctx: &Ctx<'_>, commander: Commander, req: Cs25020) -> Option<Reply<Sc25021>> {
    let base = initial(ctx)?;
    let now = ctx.clock.unix_seconds();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        if !valid_name(&req.name, 20) {
            return Err(());
        }
        let mut state = doc.meowfficer.clone().unwrap_or(base);
        let cat = state.commanders.get_mut(&req.commanderid).ok_or(())?;
        if cat.name == req.name
            || (cat.rename_time != 0 && now < cat.rename_time.saturating_add(CAT_RENAME_COOLDOWN))
        {
            return Err(());
        }
        cat.name = req.name;
        cat.rename_time = now;
        let updated = cat.clone();
        doc.meowfficer = Some(state);
        Ok::<_, ()>(updated)
    })?;
    Some(match result {
        Ok(cat) => Reply::from(Sc25021 { result: 0 })
            .with_push(25039, &meowfficer::push_for(&[(req.commanderid, cat)])),
        Err(_) => Reply::from(Sc25021 { result: 1 }),
    })
}

fn equip(groups: &mut [Vec<u8>], state: &MeowfficerState, req: &Cs25006) -> Result<(), ()> {
    if req.pos == 0 || req.pos as usize > SLOTS {
        return Err(());
    }
    if req.commanderid != 0
        && (!state.commanders.contains_key(&req.commanderid)
            || state
                .home
                .as_ref()
                .is_some_and(|h| h.slots.iter().any(|s| s.commander_id == req.commanderid)))
    {
        return Err(());
    }
    let mut selected = None;
    let mut messages = Vec::new();
    for (index, raw) in groups.iter().enumerate() {
        let message = WireMessage::parse(raw).ok_or(())?;
        if message.last_varint(1) == Some(u64::from(req.groupid)) {
            selected = Some(index);
        }
        for value in message.repeated(4) {
            let item = Commandersinfo::decode(value.as_bytes().ok_or(())?).map_err(|_| ())?;
            if req.commanderid != 0
                && item.id == req.commanderid
                && (message.last_varint(1) != Some(u64::from(req.groupid)) || item.pos != req.pos)
            {
                return Err(());
            }
        }
        messages.push(message);
    }
    let index = selected.ok_or(())?;
    let msg = &mut messages[index];
    let mut found = false;
    let mut next = Vec::new();
    for f in msg.fields.drain(..) {
        if f.tag == 4 {
            let item = Commandersinfo::decode(f.value.as_bytes().ok_or(())?).map_err(|_| ())?;
            if item.pos == req.pos {
                found = true;
                continue;
            }
        }
        next.push(f);
    }
    if req.commanderid == 0 && !found {
        return Err(());
    }
    if req.commanderid != 0 {
        next.push(WireField {
            tag: 4,
            value: WireValue::LengthDelimited(
                Commandersinfo {
                    pos: req.pos,
                    id: req.commanderid,
                }
                .encode_to_vec(),
            ),
        });
    }
    msg.fields = next;
    groups[index] = msg.encode();
    Ok(())
}

pub fn equip_route(ctx: &Ctx<'_>, commander: Commander, req: Cs25006) -> Option<Sc25007> {
    let base = initial(ctx)?;
    let snapshot_groups = ctx.snapshot?.fleet_groups()?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let state = doc.meowfficer.as_ref().unwrap_or(&base);
        let mut groups = doc.fleet_groups.clone().unwrap_or(snapshot_groups);
        equip(&mut groups, state, &req)?;
        doc.fleet_groups = Some(groups);
        Ok::<_, ()>(())
    })?;
    Some(Sc25007 {
        result: u32::from(result.is_err()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::document::Meowfficer;
    #[test]
    fn preset_preserves_second_slot_and_rejects_invalid_entries() {
        let mut state = MeowfficerState::default();
        state.commanders.insert(
            9,
            Meowfficer {
                template_id: 1,
                ..Default::default()
            },
        );
        assert!(set_preset(&mut state, 1, &[Commandersinfo { pos: 2, id: 9 }]).is_ok());
        assert_eq!(state.presets[0].commander_ids, [0, 9]);
        assert_eq!(
            meowfficer::preset_info(&state.presets[0]).commandersid[0].pos,
            2
        );
        assert!(
            set_preset(
                &mut state,
                1,
                &[
                    Commandersinfo { pos: 1, id: 9 },
                    Commandersinfo { pos: 2, id: 9 }
                ]
            )
            .is_err()
        );
        assert!(set_preset(&mut state, 4, &[Commandersinfo { pos: 1, id: 9 }]).is_err());
    }
    #[test]
    fn fleet_equip_and_remove_survive_wire_roundtrip() {
        let mut state = MeowfficerState::default();
        state.commanders.insert(
            9,
            Meowfficer {
                template_id: 1,
                ..Default::default()
            },
        );
        let mut groups = vec![vec![8, 1]];
        let mut req = Cs25006 {
            groupid: 1,
            pos: 2,
            commanderid: 9,
        };
        assert!(equip(&mut groups, &state, &req).is_ok());
        let parsed = WireMessage::parse(&groups[0]).unwrap();
        assert_eq!(
            Commandersinfo::decode(parsed.length_delimited(4).unwrap())
                .unwrap()
                .id,
            9
        );
        req.commanderid = 0;
        assert!(equip(&mut groups, &state, &req).is_ok());
        assert!(equip(&mut groups, &state, &req).is_err());
    }
}
