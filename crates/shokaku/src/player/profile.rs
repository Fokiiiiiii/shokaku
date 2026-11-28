use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{Cs11019, Cs11030, Cs11034, Sc11020, Sc11031, Sc11035},
    wire::{WireField, WireMessage, WireValue},
};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

const COMMON_FLAG_LIMIT: usize = 4096;
const LOADING_PIC_LIMIT: usize = 12;
const INVALID_OPERATION: u32 = 1;
const DATABASE_ERROR: u32 = 11;
const SYSTEM_ERROR: u32 = 12;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MainProfileState {
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub common_flags: BTreeSet<u32>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub cancelled_common_flags: BTreeSet<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub livingarea_cover_id: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loading_pics: Option<LoadingPics>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LoadingPics {
    pub open_flag: u32,
    pub gallery: Vec<u32>,
    pub manga: Vec<u32>,
}

impl MainProfileState {
    pub fn valid(&self) -> bool {
        self.common_flags.len() <= COMMON_FLAG_LIMIT
            && !self.common_flags.contains(&0)
            && self.cancelled_common_flags.len() <= COMMON_FLAG_LIMIT
            && !self.cancelled_common_flags.contains(&0)
            && self.loading_pics.as_ref().is_none_or(|pics| {
                pics.open_flag <= 1
                    && pics.gallery.len() + pics.manga.len() <= LOADING_PIC_LIMIT
                    && pics.gallery.iter().all(|id| *id != 0)
                    && pics.manga.iter().all(|id| *id != 0)
                    && pics.gallery.iter().copied().collect::<BTreeSet<_>>().len()
                        == pics.gallery.len()
                    && pics.manga.iter().copied().collect::<BTreeSet<_>>().len() == pics.manga.len()
            })
    }
}

pub struct CommonFlag;
impl Packet for CommonFlag {
    const REQUEST: u16 = 11019;
    const RESPONSE: u16 = 11020;
    type Request = Cs11019;
    type Response = Sc11020;
}

pub struct LivingAreaCover;
impl Packet for LivingAreaCover {
    const REQUEST: u16 = 11030;
    const RESPONSE: u16 = 11031;
    type Request = Cs11030;
    type Response = Sc11031;
}

pub struct LoadingPicsPacket;
impl Packet for LoadingPicsPacket {
    const REQUEST: u16 = 11034;
    const RESPONSE: u16 = 11035;
    type Request = Cs11034;
    type Response = Sc11035;
}

fn persist(ctx: &Ctx<'_>, commander: Commander, update: impl FnOnce(&mut MainProfileState)) -> u32 {
    let Some(state) = ctx.player_state else {
        return DATABASE_ERROR;
    };
    match state.write(Some(commander.0), |doc| {
        let settings = doc
            .main_profile
            .get_or_insert_with(MainProfileState::default);
        update(settings);
        if settings.valid() { Ok(()) } else { Err(()) }
    }) {
        Some(Ok(())) => 0,
        Some(Err(crate::player::store::StoreError::Rejected(()))) => INVALID_OPERATION,
        Some(Err(crate::player::store::StoreError::Persist(_))) => DATABASE_ERROR,
        _ => DATABASE_ERROR,
    }
}

pub fn common_flag(ctx: &Ctx<'_>, commander: Commander, request: Cs11019) -> Option<Sc11020> {
    let result = if request.flag_id == 0 {
        INVALID_OPERATION
    } else {
        persist(ctx, commander, |settings| {
            settings.common_flags.insert(request.flag_id);
            settings.cancelled_common_flags.remove(&request.flag_id);
        })
    };
    Some(Sc11020 { result })
}

pub fn livingarea_cover(ctx: &Ctx<'_>, commander: Commander, request: Cs11030) -> Option<Sc11031> {
    let id = request.livingarea_cover_id;
    let snapshot = ctx.snapshot;
    let owned = if id == 0 {
        true
    } else {
        let from_login = snapshot
            .and_then(|snapshot| snapshot.payload(11003))
            .and_then(|payload| crate::proto::Sc11003::decode(payload).ok())
            .is_some_and(|player| player.cover.covers.contains(&id));
        let from_dorm3d = ctx
            .player_state
            .and_then(|state| state.read(Some(commander.0), |doc| doc.dorm3d.clone()))
            .flatten()
            .is_some_and(|dorm3d| dorm3d.livingarea_covers.contains(&id));
        from_login || from_dorm3d
    };
    let result = if !owned {
        INVALID_OPERATION
    } else {
        persist(ctx, commander, |settings| {
            settings.livingarea_cover_id = Some(id);
        })
    };
    Some(Sc11031 { result })
}

pub fn loading_pics(ctx: &Ctx<'_>, commander: Commander, request: Cs11034) -> Option<Sc11035> {
    let Some(game_data) = ctx.gamedata else {
        return Some(Sc11035 {
            result: SYSTEM_ERROR,
        });
    };
    let gallery_valid = request
        .loading_pic_id_list_1
        .iter()
        .all(|id| *id != 0 && game_data.gallery_config.contains_key(id));
    let manga_valid = request
        .loading_pic_id_list_2
        .iter()
        .all(|id| *id != 0 && game_data.cartoon_exists(*id));
    let valid = request.loading_pic_open_flag <= 1
        && request.loading_pic_id_list_1.len() + request.loading_pic_id_list_2.len()
            <= LOADING_PIC_LIMIT
        && gallery_valid
        && manga_valid
        && request
            .loading_pic_id_list_1
            .iter()
            .copied()
            .collect::<BTreeSet<_>>()
            .len()
            == request.loading_pic_id_list_1.len()
        && request
            .loading_pic_id_list_2
            .iter()
            .copied()
            .collect::<BTreeSet<_>>()
            .len()
            == request.loading_pic_id_list_2.len();
    let result = if !valid {
        INVALID_OPERATION
    } else {
        persist(ctx, commander, |settings| {
            settings.loading_pics = Some(LoadingPics {
                open_flag: request.loading_pic_open_flag,
                gallery: request.loading_pic_id_list_1,
                manga: request.loading_pic_id_list_2,
            });
        })
    };
    Some(Sc11035 { result })
}

pub fn project(payload: &[u8], state: &MainProfileState) -> Option<Vec<u8>> {
    let mut wire = WireMessage::parse(payload)?;
    if !state.common_flags.is_empty() {
        let mut existing = crate::proto::Sc11003::decode(payload).ok()?.flag_list;
        existing.retain(|flag| !state.cancelled_common_flags.contains(flag));
        existing.extend(state.common_flags.iter().copied());
        existing.sort_unstable();
        existing.dedup();
        wire.fields.retain(|field| field.tag != 28);
        wire.fields
            .extend(existing.into_iter().map(|flag| WireField {
                tag: 28,
                value: WireValue::Varint(u64::from(flag)),
            }));
    }
    if let Some(id) = state.livingarea_cover_id {
        let player = crate::proto::Sc11003::decode(payload).ok()?;
        let mut cover = player.cover;
        cover.id = id;
        wire.set_length_delimited(47, cover.encode_to_vec());
    }
    if let Some(pics) = &state.loading_pics {
        wire.fields.retain(|field| !matches!(field.tag, 53..=55));
        wire.fields.push(WireField {
            tag: 53,
            value: WireValue::Varint(u64::from(pics.open_flag)),
        });
        wire.fields.extend(pics.gallery.iter().map(|id| WireField {
            tag: 54,
            value: WireValue::Varint(u64::from(*id)),
        }));
        wire.fields.extend(pics.manga.iter().map(|id| WireField {
            tag: 55,
            value: WireValue::Varint(u64::from(*id)),
        }));
    }
    Some(wire.encode())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_state_checks_flag_and_loading_picture_bounds() {
        let mut state = MainProfileState {
            common_flags: BTreeSet::from([7]),
            cancelled_common_flags: BTreeSet::new(),
            livingarea_cover_id: Some(100101),
            loading_pics: Some(LoadingPics {
                open_flag: 1,
                gallery: vec![11, 12],
                manga: vec![21],
            }),
        };
        assert!(state.valid());
        state.loading_pics.as_mut().unwrap().open_flag = 2;
        assert!(!state.valid());
        state.loading_pics.as_mut().unwrap().open_flag = 0;
        state.common_flags.insert(0);
        assert!(!state.valid());
    }

    #[test]
    fn profile_projection_updates_flags_cover_and_loading_pictures() {
        let base = crate::proto::Sc11003::default().encode_to_vec();
        let state = MainProfileState {
            common_flags: BTreeSet::from([90, 91]),
            cancelled_common_flags: BTreeSet::new(),
            livingarea_cover_id: Some(100101),
            loading_pics: Some(LoadingPics {
                open_flag: 1,
                gallery: vec![11, 12],
                manga: vec![21],
            }),
        };
        let projected =
            crate::proto::Sc11003::decode(project(&base, &state).unwrap().as_slice()).unwrap();
        assert_eq!(projected.flag_list, vec![90, 91]);
        assert_eq!(projected.cover.id, 100101);
        assert_eq!(projected.loading_pic_open_flag, 1);
        assert_eq!(projected.loading_pic_id_list_1, vec![11, 12]);
        assert_eq!(projected.loading_pic_id_list_2, vec![21]);
    }

    #[test]
    fn cancelled_common_flag_projection_suppresses_snapshot_flag() {
        let payload = crate::proto::Sc11003 {
            flag_list: vec![7, 8],
            ..crate::proto::Sc11003::default()
        }
        .encode_to_vec();
        let state = MainProfileState {
            cancelled_common_flags: BTreeSet::from([7]),
            common_flags: BTreeSet::from([9]),
            ..MainProfileState::default()
        };
        let projected =
            crate::proto::Sc11003::decode(project(&payload, &state).unwrap().as_slice()).unwrap();
        assert_eq!(projected.flag_list, vec![8, 9]);
    }
}
