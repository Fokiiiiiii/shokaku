use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MangaState {
    pub read: BTreeMap<u32, bool>,
    pub liked: BTreeMap<u32, bool>,
}

impl MangaState {
    pub fn valid(&self) -> bool {
        self.read
            .keys()
            .chain(self.liked.keys())
            .all(|id| (1..=65536).contains(id))
    }
}

pub struct Read;
impl Packet for Read {
    const REQUEST: u16 = 17509;
    const RESPONSE: u16 = 17510;
    type Request = proto::Cs17509;
    type Response = proto::Sc17510;
}
pub struct Like;
impl Packet for Like {
    const REQUEST: u16 = 17511;
    const RESPONSE: u16 = 17512;
    type Request = proto::Cs17511;
    type Response = proto::Sc17512;
}

fn update(ctx: &Ctx<'_>, commander: Commander, id: u32, action: Option<u32>) -> Option<u32> {
    let data = ctx.gamedata?;
    if id == 0 || id > 65536 || !data.cartoon_exists(id) || action.is_some_and(|a| a > 1) {
        return Some(1);
    }
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let manga = doc.manga.get_or_insert_with(MangaState::default);
        if let Some(action) = action {
            manga.liked.insert(id, action == 0);
        } else {
            manga.read.insert(id, true);
        }
        Ok::<_, ()>(())
    })?;
    Some(u32::from(result.is_err()))
}
pub fn read(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs17509,
) -> Option<proto::Sc17510> {
    Some(proto::Sc17510 {
        result: update(ctx, commander, request.id, None)?,
    })
}
pub fn like(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs17511,
) -> Option<proto::Sc17512> {
    Some(proto::Sc17512 {
        result: update(ctx, commander, request.id, Some(request.action))?,
    })
}

pub fn apply_marks(marks: &mut Vec<u32>, changes: &BTreeMap<u32, bool>) {
    for (&id, &value) in changes {
        let index = ((id - 1) / 32) as usize;
        marks.resize(marks.len().max(index + 1), 0);
        let mask = 1u32 << ((id - 1) % 32);
        if value {
            marks[index] |= mask;
        } else {
            marks[index] &= !mask;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn manga_marks_preserve_snapshot_and_handle_word_boundaries() {
        let mut marks = vec![1, 1];
        apply_marks(
            &mut marks,
            &[(1, false), (32, true), (33, false), (65, true)].into(),
        );
        assert_eq!(marks, vec![1 << 31, 0, 1]);
    }
    #[test]
    fn manga_state_rejects_invalid_ids() {
        for id in [0, 65537, u32::MAX] {
            assert!(
                !MangaState {
                    read: [(id, true)].into(),
                    liked: BTreeMap::new()
                }
                .valid()
            );
        }
    }
}
