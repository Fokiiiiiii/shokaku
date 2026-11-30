use crate::network::router::{Commander, Ctx};
use crate::proto::*;
use prost::Message;
use std::collections::BTreeSet;

macro_rules! packet {
    ($name:ident, $request:ty, $response:ty, $id:expr) => {
        pub struct $name;
        impl crate::packet::Packet for $name {
            const REQUEST: u16 = $id;
            const RESPONSE: u16 = $id + 1;
            type Request = $request;
            type Response = $response;
        }
    };
}
packet!(Flags, Cs21002, Sc21003, 21002);
packet!(Invite, Cs21008, Sc21009, 21008);

fn update<T>(
    ctx: &Ctx<'_>,
    commander: Commander,
    f: impl FnOnce(&mut Sc21201, &str, &mut Option<u32>) -> Option<T>,
) -> Option<Result<T, crate::player::store::StoreError<()>>> {
    ctx.player_state?.write(Some(commander.0), |doc| {
        let mut snapshot = match &doc.island {
            Some(saved) => Sc21201::decode(saved.snapshot.as_slice()).map_err(|_| ())?,
            None => crate::island::snapshot::initial(commander.0, ctx.gamedata),
        };
        let mut invite_reset = doc.island_invite_reset;
        let value = f(&mut snapshot, &doc.region, &mut invite_reset).ok_or(())?;
        let saved = crate::island::snapshot::IslandState {
            snapshot: snapshot.encode_to_vec(),
        };
        if !saved.valid(commander.0) {
            return Err(());
        }
        doc.island = Some(saved);
        doc.island_invite_reset = invite_reset;
        Ok(value)
    })
}

fn set_flags(snapshot: &mut Sc21201, request: &Cs21002) -> Option<()> {
    let mut seen = BTreeSet::new();
    if request
        .open_flag
        .iter()
        .chain(&request.close_flag)
        .any(|v| !(1..=5).contains(v) || !seen.insert(*v))
    {
        return None;
    }
    let flags = &mut snapshot.island.public_data.flag_list;
    flags.retain(|v| !request.close_flag.contains(v));
    for flag in &request.open_flag {
        if !flags.contains(flag) {
            flags.push(*flag);
        }
    }
    Some(())
}

pub fn flags(ctx: &Ctx<'_>, commander: Commander, request: Cs21002) -> Option<Sc21003> {
    Some(Sc21003 {
        result: u32::from(update(ctx, commander, |s, _, _| set_flags(s, &request))?.is_err()),
    })
}

pub(crate) fn reset_invite_day(
    snapshot: &mut Sc21201,
    now: u32,
    region: &str,
    reset: &mut Option<u32>,
) {
    let anchor = match region {
        "EN" => 1_606_114_800,
        "CN" | "TW" => 1_606_060_800,
        _ => 1_606_057_200,
    };
    let next = crate::island::config::next_boundary(now, anchor, crate::island::config::DAY);
    if *reset != Some(next)
        && let Some(private) = snapshot.island.private_data.as_mut()
    {
        private.daily_list.retain(|entry| entry.key != 4);
        *reset = Some(next);
    }
}

fn refresh(
    snapshot: &mut Sc21201,
    commander: u32,
    now: u32,
    region: &str,
    reset: &mut Option<u32>,
) -> Option<String> {
    reset_invite_day(snapshot, now, region, reset);
    let private = snapshot.island.private_data.as_mut()?;
    let refresh = !private.invite_code.is_empty();
    if refresh
        && private
            .daily_list
            .iter()
            .any(|entry| entry.key == 4 && entry.value != 0)
    {
        return None;
    }
    let sequence = private
        .invite_code
        .get(8..)
        .and_then(|s| u32::from_str_radix(s, 16).ok())
        .unwrap_or(0)
        .wrapping_add(1);
    let code = format!("{commander:08X}{sequence:08X}");
    private.invite_code = code.clone();
    if refresh {
        private.daily_list.retain(|entry| entry.key != 4);
        private.daily_list.push(Kvdata { key: 4, value: 1 });
    }
    Some(code)
}

pub fn invite(ctx: &Ctx<'_>, commander: Commander, request: Cs21008) -> Option<Sc21009> {
    let now = ctx.clock.unix_seconds();
    let result = update(ctx, commander, |s, region, reset| {
        if request.r#type != 0 {
            return None;
        }
        refresh(s, commander.0, now, region, reset)
    })?;
    Some(match result {
        Ok(invite_code) => Sc21009 {
            result: 0,
            invite_code,
        },
        Err(_) => Sc21009 {
            result: 1,
            invite_code: String::new(),
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invite_refresh_resets_at_server_day_boundary() {
        let mut snapshot = crate::island::snapshot::initial(123, None);
        let anchor = 1_606_057_200;
        let mut reset = None;
        let first = refresh(&mut snapshot, 123, anchor + 10, "JP", &mut reset).unwrap();
        let second = refresh(&mut snapshot, 123, anchor + 20, "JP", &mut reset).unwrap();
        assert_ne!(first, second);
        assert!(refresh(&mut snapshot, 123, anchor + 30, "JP", &mut reset).is_none());
        let third = refresh(
            &mut snapshot,
            123,
            anchor + crate::island::config::DAY,
            "JP",
            &mut reset,
        )
        .unwrap();
        assert_ne!(second, third);
    }
}
