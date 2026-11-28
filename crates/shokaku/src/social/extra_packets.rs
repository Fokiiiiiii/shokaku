use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto,
};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const RESULT_OK: u32 = 0;
const RESULT_INVALID: u32 = 1;
const RESULT_NOT_FOUND: u32 = 20;
const RESULT_REPORT_LIMIT: u32 = u32::MAX;
const MAX_CLAIMS: usize = 10_000;
const MAX_REPORTS: usize = 4096;
const DAILY_REPORT_LIMIT: usize = 10;
const DAY_SECONDS: u32 = 86_400;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SocialExtraState {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub trophy_claims: BTreeMap<u32, u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub equip_code_reports: BTreeMap<u32, u32>,
}

impl SocialExtraState {
    pub fn valid(&self) -> bool {
        self.trophy_claims.len() <= MAX_CLAIMS
            && self
                .trophy_claims
                .iter()
                .all(|(id, time)| *id != 0 && *time != 0)
            && self.equip_code_reports.len() <= MAX_REPORTS
            && self
                .equip_code_reports
                .iter()
                .all(|(id, time)| *id != 0 && *time != 0)
    }
}

pub struct TrophyClaim;
impl Packet for TrophyClaim {
    const REQUEST: u16 = 17_301;
    const RESPONSE: u16 = 17_302;
    type Request = proto::Cs17301;
    type Response = proto::Sc17302;
}

pub struct EquipCodeReport;
impl Packet for EquipCodeReport {
    const REQUEST: u16 = 17_607;
    const RESPONSE: u16 = 17_608;
    type Request = proto::Cs17607;
    type Response = proto::Sc17608;
}

pub struct ThemePreviews;
impl Packet for ThemePreviews {
    const REQUEST: u16 = 19_131;
    const RESPONSE: u16 = 19_132;
    type Request = proto::Cs19131;
    type Response = proto::Sc19132;
}

pub fn trophy_claim(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs17301,
) -> Option<proto::Sc17302> {
    let now = ctx.clock.unix_seconds().max(1);
    let Some(data) = ctx.gamedata else {
        return Some(proto::Sc17302 {
            result: RESULT_INVALID,
            timestamp: None,
            next: Vec::new(),
        });
    };
    let progress = ctx
        .snapshot?
        .payload(17_001)
        .and_then(|bytes| proto::Sc17001::decode(bytes).ok())?;
    let Some(medal) = data.medal_template(request.id) else {
        return Some(proto::Sc17302 {
            result: RESULT_INVALID,
            timestamp: None,
            next: Vec::new(),
        });
    };
    let target_num = medal
        .get("target_num")
        .and_then(serde_json::Value::as_u64)? as u32;
    let target_type = medal
        .get("target_type")
        .and_then(serde_json::Value::as_u64)
        .unwrap_or_default() as u32;
    let Some(entry) = progress
        .progress_list
        .iter()
        .find(|entry| entry.id == request.id)
    else {
        return Some(proto::Sc17302 {
            result: RESULT_INVALID,
            timestamp: None,
            next: Vec::new(),
        });
    };
    let already_claimed = ctx.player_state?.read(Some(commander.0), |doc| {
        doc.social_extra_packets
            .as_ref()
            .and_then(|state| state.trophy_claims.get(&request.id))
            .is_some()
    })?;
    let complete = if target_type == 9999 {
        false
    } else if target_type == 160 {
        let subs = medal
            .get("target_id")
            .and_then(serde_json::Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(serde_json::Value::as_u64)
            .map(|id| id as u32);
        let claimed_subs = subs
            .filter(|id| {
                ctx.player_state
                    .and_then(|state| {
                        state.read(Some(commander.0), |doc| {
                            doc.social_extra_packets
                                .as_ref()
                                .and_then(|extra| extra.trophy_claims.get(id))
                                .is_some()
                        })
                    })
                    .unwrap_or(false)
                    || progress
                        .progress_list
                        .iter()
                        .any(|sub| sub.id == *id && sub.timestamp != 0)
            })
            .count();
        claimed_subs >= target_num as usize
    } else {
        entry.progress >= target_num
    };
    if already_claimed || !complete || entry.timestamp != 0 {
        return Some(proto::Sc17302 {
            result: RESULT_INVALID,
            timestamp: None,
            next: Vec::new(),
        });
    }
    let next = medal
        .get("next")
        .and_then(serde_json::Value::as_u64)
        .and_then(|id| u32::try_from(id).ok())
        .filter(|id| *id != 0)
        .and_then(|id| next_medal_info(data, id, &progress))
        .unwrap_or_default();
    let claimed = ctx.player_state?.write(Some(commander.0), |doc| {
        let state = doc
            .social_extra_packets
            .get_or_insert_with(SocialExtraState::default);
        if state.trophy_claims.contains_key(&request.id) {
            return Err(());
        }
        state.trophy_claims.insert(request.id, now);
        Ok(())
    })?;
    Some(proto::Sc17302 {
        result: if claimed.is_ok() {
            RESULT_OK
        } else {
            RESULT_INVALID
        },
        timestamp: claimed.ok().map(|()| now),
        next,
    })
}

fn next_medal_info(
    data: &crate::player::gamedata::GameData,
    id: u32,
    progress: &proto::Sc17001,
) -> Option<Vec<proto::AchievementInfo>> {
    let medal = data.medal_template(id)?;
    let ids = std::iter::once(id).chain(
        medal
            .get("target_id")
            .and_then(serde_json::Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(serde_json::Value::as_u64)
            .filter_map(|value| u32::try_from(value).ok()),
    );
    Some(
        ids.map(|id| {
            let existing = progress.progress_list.iter().find(|entry| entry.id == id);
            proto::AchievementInfo {
                id,
                progress: existing.map_or(0, |entry| entry.progress),
                timestamp: existing.map_or(0, |entry| entry.timestamp),
            }
        })
        .collect(),
    )
}

pub fn report_equip_code(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs17607,
) -> Option<proto::Sc17608> {
    let now = ctx.clock.unix_seconds().max(1);
    let result = if !matches!(request.report_type, 1 | 2) || request.shareid == 0 {
        RESULT_INVALID
    } else {
        let state = ctx.player_state?;
        let result = state.write(Some(commander.0), |doc| {
            let shared = doc
                .ship_social
                .as_ref()
                .and_then(|social| social.equip_codes.get(&request.shareid))
                .is_some_and(|code| code.shipgroup == request.shipgroup);
            if !shared {
                return Ok::<u32, ()>(RESULT_NOT_FOUND);
            }
            let reports = doc
                .social_extra_packets
                .get_or_insert_with(SocialExtraState::default);
            let day = server_day(now, &doc.region);
            let today = reports
                .equip_code_reports
                .values()
                .filter(|reported_at| server_day(**reported_at, &doc.region) == day)
                .count();
            if !reports.equip_code_reports.contains_key(&request.shareid)
                && today >= DAILY_REPORT_LIMIT
            {
                return Ok(RESULT_REPORT_LIMIT);
            }
            if reports.equip_code_reports.len() >= MAX_REPORTS
                && !reports.equip_code_reports.contains_key(&request.shareid)
            {
                return Ok(RESULT_INVALID);
            }
            reports.equip_code_reports.insert(request.shareid, now);
            Ok(RESULT_OK)
        })?;
        result.unwrap_or(RESULT_INVALID)
    };
    Some(proto::Sc17608 {
        result: if result == RESULT_REPORT_LIMIT {
            u32::MAX
        } else {
            result
        },
    })
}

fn server_day(unix_seconds: u32, region: &str) -> i64 {
    let offset = match region {
        "JP" | "KR" => 9 * 60 * 60,
        "EN" => -7 * 60 * 60,
        _ => 8 * 60 * 60,
    };
    (i64::from(unix_seconds) + offset) / i64::from(DAY_SECONDS)
}

pub fn theme_previews(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs19131,
) -> Option<proto::Sc19132> {
    let list = ctx.player_state?.read(Some(commander.0), |doc| {
        request
            .id_list
            .iter()
            .filter_map(|id| {
                let bytes = doc.theme_lists.as_ref()?.custom.get(id)?;
                let theme = proto::Dormtheme::decode(bytes.as_slice()).ok()?;
                (!theme.icon_image_md5.is_empty()).then_some(proto::ThemeMd5 {
                    id: id.clone(),
                    md5: theme.icon_image_md5,
                })
            })
            .collect()
    })?;
    Some(proto::Sc19132 { list })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        login::Region,
        network::router::FixedClock,
        player::{commander_lookup::AuthenticatedProfile, state::PlayerState},
    };
    use std::{
        fs,
        path::PathBuf,
        sync::atomic::{AtomicUsize, Ordering},
    };

    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let path = std::env::temp_dir().join(format!(
                "social-extra-packets-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn player() -> (TempDir, crate::player::state::PlayerState) {
        let temp = TempDir::new();
        let path = temp.0.join("state.json");
        fs::write(&path, r#"{"region":"JP","account_id":77,"commander_id":77,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined"}"#).unwrap();
        let state = PlayerState::load(
            &path,
            Region::Jp,
            AuthenticatedProfile {
                account_id: 77,
                commander_id: 77,
                level: 1,
            },
            &Default::default(),
        )
        .unwrap();
        (temp, state)
    }

    #[test]
    fn theme_preview_returns_saved_icon_hashes_and_omits_missing_ids() {
        let (_temp, state) = player();
        let mut lists = crate::backyard::theme_lists::ThemeLists::default();
        let theme = proto::Dormtheme {
            id: "theme-a".into(),
            name: "Theme".into(),
            user_id: 7,
            pos: 1,
            like_count: 0,
            fav_count: 0,
            upload_time: 1,
            icon_image_md5: "abc123".into(),
            image_md5: "def456".into(),
            furniture_put_list: Vec::new(),
        };
        lists.custom.insert("theme-a".into(), theme.encode_to_vec());
        assert!(matches!(
            state.write(Some(77), |doc| {
                doc.theme_lists = Some(lists);
                Ok::<_, ()>(())
            }),
            Some(Ok(()))
        ));
        let response = theme_previews(
            &Ctx {
                player_state: Some(&state),
                grant: None,
                snapshot: None,
                gamedata: None,
                clock: &FixedClock(1),
            },
            Commander(77),
            proto::Cs19131 {
                id_list: vec!["theme-a".into(), "gone".into()],
            },
        )
        .unwrap();
        assert_eq!(response.list.len(), 1);
        assert_eq!(response.list[0].id, "theme-a");
        assert_eq!(response.list[0].md5, "abc123");
    }

    #[test]
    fn valid_equip_code_report_is_saved_and_duplicate_reports_do_not_use_extra_quota() {
        let (_temp, state) = player();
        assert!(matches!(
            state.write(Some(77), |doc| {
                doc.ship_social = Some(crate::ship::social::ShipSocialState {
                    display_medals: Vec::new(),
                    equip_codes: [(
                        9001,
                        crate::ship::social::SavedEquipCode {
                            shipgroup: 91,
                            eqcode: "abc&2r&1&9".into(),
                            shared_at: 1,
                            like: 0,
                            last_liked_day: None,
                        },
                    )]
                    .into_iter()
                    .collect(),
                });
                Ok::<_, ()>(())
            }),
            Some(Ok(()))
        ));
        let clock = FixedClock(1_700_000_000);
        let ctx = Ctx {
            player_state: Some(&state),
            grant: None,
            snapshot: None,
            gamedata: None,
            clock: &clock,
        };
        let request = proto::Cs17607 {
            shipgroup: 91,
            shareid: 9001,
            report_type: 1,
        };
        assert_eq!(
            report_equip_code(&ctx, Commander(77), request.clone())
                .unwrap()
                .result,
            0
        );
        assert_eq!(
            report_equip_code(&ctx, Commander(77), request)
                .unwrap()
                .result,
            0
        );
        assert_eq!(
            state.read(Some(77), |doc| doc
                .social_extra_packets
                .as_ref()
                .and_then(|extra| extra.equip_code_reports.get(&9001))
                .copied()),
            Some(Some(1_700_000_000))
        );
    }

    #[test]
    fn report_day_uses_each_region_server_timezone() {
        assert_ne!(server_day(54_000, "JP"), server_day(54_000, "CN"));
        assert_ne!(server_day(54_000, "EN"), server_day(54_000, "JP"));
        assert_eq!(server_day(90_000, "JP"), server_day(90_001, "JP"));
    }
}
