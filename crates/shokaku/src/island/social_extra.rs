use crate::network::router::{Commander, Ctx};
use crate::proto::*;
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const THEME_LIMIT: u32 = 5;
const THEME_BYTES: usize = 262_144;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Themes {
    entries: BTreeMap<u32, Vec<u8>>,
}

impl Themes {
    pub(crate) fn list(&self) -> Vec<PbPlacementTheme> {
        self.entries
            .values()
            .filter_map(|bytes| PbPlacementTheme::decode(bytes.as_slice()).ok())
            .collect()
    }

    pub fn valid(&self) -> bool {
        self.entries.len() <= THEME_LIMIT as usize
            && self.entries.iter().all(|(id, bytes)| {
                (1..=THEME_LIMIT).contains(id)
                    && bytes.len() <= THEME_BYTES
                    && PbPlacementTheme::decode(bytes.as_slice()).is_ok_and(|theme| theme.id == *id)
            })
    }
}

macro_rules! packet {
    ($name:ident, $req:ty, $resp:ty, $id:expr) => {
        pub struct $name;
        impl crate::packet::Packet for $name {
            const REQUEST: u16 = $id;
            const RESPONSE: u16 = $id + 1;
            type Request = $req;
            type Response = $resp;
        }
    };
}
packet!(Invite, Cs21312, Sc21313, 21312);
packet!(Tags, Cs21315, Sc21316, 21315);
packet!(SaveTheme, Cs21317, Sc21318, 21317);
packet!(DeleteTheme, Cs21319, Sc21320, 21319);

pub fn invite(ctx: &Ctx<'_>, commander: Commander, req: Cs21312) -> Option<Sc21313> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut snapshot = match &doc.island {
            Some(saved) => Sc21201::decode(saved.snapshot.as_slice()).map_err(|_| ())?,
            None => crate::island::snapshot::initial(commander.0, ctx.gamedata),
        };
        crate::island::social::refresh(&mut snapshot, ctx.clock.unix_seconds());
        let public = &mut snapshot.island.public_data;
        for id in req.friend_list {
            if !public.tree_gift_invited.contains(&id) {
                public.tree_gift_invited.push(id);
            }
        }
        let saved = crate::island::snapshot::IslandState {
            snapshot: snapshot.encode_to_vec(),
        };
        if !saved.valid(commander.0) {
            return Err(());
        }
        doc.island = Some(saved);
        Ok(())
    })?;
    Some(Sc21313 {
        result: u32::from(result.is_err()),
    })
}

pub fn tags(ctx: &Ctx<'_>, commander: Commander, req: Cs21315) -> Option<Sc21316> {
    let gift_list = ctx.player_state?.read(Some(commander.0), |doc| {
        let Some(snapshot) = doc
            .island
            .as_ref()
            .and_then(|s| Sc21201::decode(s.snapshot.as_slice()).ok())
        else {
            return vec![];
        };
        let p = snapshot.island.public_data;
        req.user_id_list
            .into_iter()
            .filter(|id| *id == commander.0)
            .map(|id| Kvdata2 {
                key: id,
                value1: p.tree_gift_timestamp,
                value2: if p.tree_gift_timestamp > ctx.clock.unix_seconds() {
                    p.tree_gift_count
                } else {
                    0
                },
            })
            .collect()
    })?;
    Some(Sc21316 { gift_list })
}

pub fn save_theme(ctx: &Ctx<'_>, commander: Commander, req: Cs21317) -> Option<Sc21318> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let theme = req.theme;
        let bytes = theme.encode_to_vec();
        if !(1..=THEME_LIMIT).contains(&theme.id) || bytes.len() > THEME_BYTES {
            return Err(());
        }
        doc.island_themes
            .get_or_insert_with(Themes::default)
            .entries
            .insert(theme.id, bytes);
        Ok(())
    })?;
    Some(Sc21318 {
        result: u32::from(result.is_err()),
    })
}

pub fn delete_theme(ctx: &Ctx<'_>, commander: Commander, req: Cs21319) -> Option<Sc21320> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        if !(1..=THEME_LIMIT).contains(&req.id) {
            return Err(());
        }
        if let Some(themes) = &mut doc.island_themes {
            themes.entries.remove(&req.id);
        }
        Ok(())
    })?;
    Some(Sc21320 {
        result: u32::from(result.is_err()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn island_theme_round_trip_and_replacement() {
        let mut themes = Themes::default();
        let mut theme = PbPlacementTheme {
            id: 1,
            name: "first".into(),
            placed_data: Default::default(),
        };
        themes.entries.insert(theme.id, theme.encode_to_vec());
        theme.name = "second".into();
        themes.entries.insert(theme.id, theme.encode_to_vec());
        assert!(themes.valid());
        assert_eq!(
            PbPlacementTheme::decode(themes.entries[&1].as_slice())
                .unwrap()
                .name,
            "second"
        );
        themes.entries.remove(&1);
        assert!(themes.entries.is_empty());
    }
}
