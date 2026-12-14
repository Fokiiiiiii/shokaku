use crate::{
    inventory::ledger::{Cost, DropKind, Inventory},
    network::router::{Commander, Ctx},
    packet::Packet,
    player::gamedata::value_entries_from,
    proto,
    wire::{WireField, WireMessage, WireValue},
};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const INVALID: u32 = 1;
const MAX_ID: u32 = 65536;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppreciationState {
    pub gallery: BTreeMap<u32, bool>,
    pub music: BTreeMap<u32, bool>,
    pub gallery_likes: BTreeMap<u32, bool>,
    pub music_likes: BTreeMap<u32, bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub player_settings: Option<(u32, u32)>,
}
impl AppreciationState {
    pub fn valid(&self) -> bool {
        [
            &self.gallery,
            &self.music,
            &self.gallery_likes,
            &self.music_likes,
        ]
        .iter()
        .all(|map| map.keys().all(|id| (1..=MAX_ID).contains(id)))
            && self
                .player_settings
                .is_none_or(|(id, mode)| id <= MAX_ID && mode <= 2)
    }
}
macro_rules! packet {
    ($name:ident, $req:ident, $res:ident, $id:literal) => {
        pub struct $name;
        impl Packet for $name {
            const REQUEST: u16 = $id;
            const RESPONSE: u16 = $id + 1;
            type Request = proto::$req;
            type Response = proto::$res;
        }
    };
}
packet!(GalleryUnlock, Cs17501, Sc17502, 17501);
packet!(MusicUnlock, Cs17503, Sc17504, 17503);
packet!(GalleryLike, Cs17505, Sc17506, 17505);
packet!(MusicLike, Cs17507, Sc17508, 17507);
packet!(MusicSettings, Cs17513, Sc17514, 17513);

fn numbers(value: &serde_json::Value) -> Option<Vec<u32>> {
    value_entries_from(value.clone())
        .ok()?
        .into_iter()
        .map(|v| u32::try_from(v.as_u64()?).ok())
        .collect()
}
fn config(value: &serde_json::Value) -> Option<(u32, u32, Vec<Cost>)> {
    let level = numbers(value.get("unlock_level")?)?;
    if level.len() != 2 {
        return None;
    }
    let costs = value_entries_from(value.get("unlock_cost")?.clone())
        .ok()?
        .into_iter()
        .map(|v| {
            let n = numbers(&v)?;
            if n.len() != 3 {
                return None;
            }
            Some(Cost {
                kind: DropKind::from_lua(n[0]),
                id: n[1],
                count: n[2].into(),
            })
        })
        .collect::<Option<Vec<_>>>()?;
    Some((level[0], level[1], costs))
}
fn update(
    ctx: &Ctx<'_>,
    commander: Commander,
    id: u32,
    action: Option<u32>,
    music: bool,
) -> Option<u32> {
    let data = ctx.gamedata?;
    let rows = if music {
        &data.music_collect_config
    } else {
        &data.gallery_config
    };
    let Some(row) = rows.get(&id).filter(|_| (1..=MAX_ID).contains(&id)) else {
        return Some(INVALID);
    };
    if action.is_some_and(|a| a > 1) {
        return Some(INVALID);
    }
    let Some((level, visibility, costs)) = config(row) else {
        return Some(INVALID);
    };
    let snapshot = ctx.snapshot?;
    let player = proto::Sc11003::decode(snapshot.payload(11003)?).ok()?;
    let inventory = Inventory::starting(snapshot)?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc.appreciation.clone().unwrap_or_default();
        let (unlocked, liked, base) = if music {
            (
                &mut state.music,
                &mut state.music_likes,
                &player.appreciation.musics,
            )
        } else {
            (
                &mut state.gallery,
                &mut state.gallery_likes,
                &player.appreciation.gallerys,
            )
        };
        let already = unlocked
            .get(&id)
            .copied()
            .unwrap_or_else(|| base.contains(&id));
        let automatic = level == 1 && visibility == 0 && costs.is_empty();
        if let Some(action) = action {
            if action == 0 && !automatic && !already {
                return Err(());
            }
            liked.insert(id, action == 0);
        } else {
            if automatic || already || player.level < level {
                return Err(());
            }
            let ledger = inventory
                .spend(&doc.inventory.clone().unwrap_or_default(), &costs)
                .map_err(|_| ())?;
            unlocked.insert(id, true);
            doc.inventory = Some(ledger);
        }
        doc.appreciation = Some(state);
        doc.change_gallery_order(
            match (music, action.is_some()) {
                (false, false) => 1,
                (true, false) => 2,
                (false, true) => 3,
                (true, true) => 4,
            },
            id,
        );
        Ok::<_, ()>(())
    })?;
    Some(if result.is_ok() { 0 } else { INVALID })
}
pub fn gallery_unlock(ctx: &Ctx<'_>, c: Commander, r: proto::Cs17501) -> Option<proto::Sc17502> {
    Some(proto::Sc17502 {
        result: update(ctx, c, r.id, None, false)?,
    })
}
pub fn music_unlock(ctx: &Ctx<'_>, c: Commander, r: proto::Cs17503) -> Option<proto::Sc17504> {
    Some(proto::Sc17504 {
        result: update(ctx, c, r.id, None, true)?,
    })
}
pub fn gallery_like(ctx: &Ctx<'_>, c: Commander, r: proto::Cs17505) -> Option<proto::Sc17506> {
    Some(proto::Sc17506 {
        result: update(ctx, c, r.id, Some(r.action), false)?,
    })
}
pub fn music_like(ctx: &Ctx<'_>, c: Commander, r: proto::Cs17507) -> Option<proto::Sc17508> {
    Some(proto::Sc17508 {
        result: update(ctx, c, r.id, Some(r.action), true)?,
    })
}

pub fn music_settings(ctx: &Ctx<'_>, c: Commander, r: proto::Cs17513) -> Option<proto::Sc17514> {
    let data = ctx.gamedata?;
    let valid = r.music_mode <= 2
        && r.music_no <= MAX_ID
        && (r.music_no == 0
            || r.music_no == 999
            || data
                .music_collect_config
                .get(&r.music_no)
                .is_some_and(|row| {
                    row.get("album_id")
                        .and_then(|v| v.as_u64())
                        .is_some_and(|id| id > 0)
                }));
    if !valid {
        return Some(proto::Sc17514 { result: INVALID });
    }
    let result = ctx.player_state?.write(Some(c.0), |doc| {
        doc.appreciation
            .get_or_insert_with(AppreciationState::default)
            .player_settings = Some((r.music_no, r.music_mode));
        Ok::<_, ()>(())
    })?;
    Some(proto::Sc17514 {
        result: u32::from(result.is_err()),
    })
}

pub fn project(payload: &[u8], state: &AppreciationState) -> Option<Vec<u8>> {
    let mut player = WireMessage::parse(payload)?;
    let mut info = WireMessage::parse(player.length_delimited(36)?)?;
    for (tag, changes) in [
        (1, &state.gallery),
        (2, &state.music),
        (3, &state.gallery_likes),
        (4, &state.music_likes),
    ] {
        if changes.is_empty() {
            continue;
        }
        info.fields.retain(|field| {
            field.tag != tag
                || match field.value {
                    WireValue::Varint(id) => !changes.contains_key(&(id as u32)),
                    _ => true,
                }
        });
        info.fields.extend(
            changes
                .iter()
                .filter(|(_, value)| **value)
                .map(|(id, _)| WireField {
                    tag,
                    value: WireValue::Varint(u64::from(*id)),
                }),
        );
    }
    if let Some((music_no, music_mode)) = state.player_settings {
        info.set_varint(5, u64::from(music_no));
        info.set_varint(6, u64::from(music_mode));
    }
    player.set_length_delimited(36, info.encode());
    Some(player.encode())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appreciation_projection_merges_changes_and_preserves_other_fields() {
        let mut info = WireMessage::default();
        info.fields.push(WireField {
            tag: 3,
            value: WireValue::Varint(2),
        });
        info.fields.push(WireField {
            tag: 3,
            value: WireValue::Varint(3),
        });
        info.set_varint(5, 99);
        let mut player = WireMessage::default();
        player.set_length_delimited(36, info.encode());
        let state = AppreciationState {
            gallery_likes: [(2, false), (4, true)].into(),
            player_settings: Some((999, 2)),
            ..Default::default()
        };
        let result = project(&player.encode(), &state).unwrap();
        let player = WireMessage::parse(&result).unwrap();
        let info = WireMessage::parse(player.length_delimited(36).unwrap()).unwrap();
        assert_eq!(
            info.repeated(3)
                .filter_map(|v| v.as_varint())
                .collect::<Vec<_>>(),
            [3, 4]
        );
        assert_eq!(info.varint(5), Some(999));
        assert_eq!(info.varint(6), Some(2));
    }
}
