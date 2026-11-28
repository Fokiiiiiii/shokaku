use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto,
};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

const MAX_THEMES: usize = 1000;
const MAX_THEME_BYTES: usize = 65536;
const CUSTOM_TYPE: i32 = 2;
const COLLECTION_TYPE: i32 = 3;
const INVALID: u32 = 1;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThemeLists {
    pub custom: BTreeMap<String, Vec<u8>>,
    pub collected: BTreeMap<String, u32>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub liked: BTreeSet<String>,
    #[serde(default)]
    pub reports: Vec<ThemeReport>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThemeReport {
    pub target_id: u32,
    pub target_name: String,
    pub theme_id: String,
    pub theme_name: String,
    pub reason: u32,
}

impl ThemeLists {
    pub fn valid(&self) -> bool {
        self.custom.len() <= MAX_THEMES
            && self.collected.len() <= MAX_THEMES
            && self.reports.len() <= 128
            && self.custom.iter().all(|(id, bytes)| {
                !id.is_empty()
                    && id.len() <= 128
                    && bytes.len() <= MAX_THEME_BYTES
                    && crate::wire::has_fields(
                        bytes,
                        <proto::Dormtheme as crate::packet::Required>::REQUIRED,
                    )
                    && proto::Dormtheme::decode(bytes.as_slice()).is_ok_and(|theme| theme.id == *id)
            })
            && self
                .collected
                .keys()
                .all(|id| !id.is_empty() && id.len() <= 128)
            && self
                .liked
                .iter()
                .all(|id| !id.is_empty() && id.len() <= 128)
            && self.reports.iter().all(|report| {
                report.target_id != 0
                    && !report.target_name.is_empty()
                    && report.target_name.chars().count() <= 64
                    && !report.theme_id.is_empty()
                    && report.theme_id.len() <= 128
                    && !report.theme_name.is_empty()
                    && report.theme_name.chars().count() <= 64
                    && report.reason != 0
            })
    }
}

pub struct Custom;
impl Packet for Custom {
    const REQUEST: u16 = 19105;
    const RESPONSE: u16 = 19106;
    type Request = proto::Cs19105;
    type Response = proto::Sc19106;
}
pub struct Collected;
impl Packet for Collected {
    const REQUEST: u16 = 19115;
    const RESPONSE: u16 = 19116;
    type Request = proto::Cs19115;
    type Response = proto::Sc19116;
}

pub fn custom(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs19105,
) -> Option<proto::Sc19106> {
    if request.typ != CUSTOM_TYPE {
        return Some(proto::Sc19106 {
            result: INVALID,
            theme_list: vec![],
        });
    }
    let themes = ctx.player_state?.read(Some(commander.0), |doc| {
        doc.theme_lists
            .as_ref()
            .map(|lists| {
                lists
                    .custom
                    .values()
                    .filter_map(|bytes| proto::Dormtheme::decode(bytes.as_slice()).ok())
                    .collect()
            })
            .unwrap_or_default()
    })?;
    Some(proto::Sc19106 {
        result: 0,
        theme_list: themes,
    })
}

pub fn collected(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs19115,
) -> Option<proto::Sc19116> {
    if request.typ != COLLECTION_TYPE {
        return Some(proto::Sc19116 {
            result: INVALID as i32,
            theme_profile_list: vec![],
        });
    }
    let themes = ctx.player_state?.read(Some(commander.0), |doc| {
        doc.theme_lists
            .as_ref()
            .map(|lists| {
                lists
                    .collected
                    .iter()
                    .map(|(id, &upload_time)| proto::DormthemeProfile {
                        id: id.clone(),
                        upload_time,
                    })
                    .collect()
            })
            .unwrap_or_default()
    })?;
    Some(proto::Sc19116 {
        result: 0,
        theme_profile_list: themes,
    })
}
