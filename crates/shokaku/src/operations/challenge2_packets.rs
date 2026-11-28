use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    player::store::StoreError,
    proto::{
        Challengeinfo, Cs24002, Cs24004, Groupinfoinchallenge, Sc24003, Sc24005, Shipinchallenge,
        Shipinfo, Userchallengeinfo,
    },
};
use serde::{Deserialize, Serialize};

pub const RESULT_INVALID: u32 = 1;
pub const MAX_MODE: u32 = 1;
pub const FULL_HP: u32 = 10_000;
pub const DEFAULT_SEASON: u32 = 1;
pub const DEFAULT_DUNGEONS: &[u32] = &[10_004, 10_009, 10_010, 10_007, 10_001];

pub struct Initial;
impl Packet for Initial {
    const REQUEST: u16 = 24002;
    const RESPONSE: u16 = 24003;
    type Request = Cs24002;
    type Response = Sc24003;
}

pub struct Info;
impl Packet for Info {
    const REQUEST: u16 = 24004;
    const RESPONSE: u16 = 24005;
    type Request = Cs24004;
    type Response = Sc24005;
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Challenge2State {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub runs: Vec<ChallengeRun>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChallengeRun {
    pub activity_id: u32,
    pub mode: u32,
    pub groups: Vec<ChallengeGroup>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChallengeGroup {
    pub id: u32,
    pub ships: Vec<u32>,
}

impl Challenge2State {
    pub fn valid(&self) -> bool {
        self.runs.len() <= 2
            && self.runs.iter().all(|run| {
                run.activity_id > 0
                    && run.mode <= MAX_MODE
                    && run.groups.len() <= 2
                    && run.groups.iter().all(|group| {
                        group.id > 0
                            && group.ships.len() <= 6
                            && group.ships.iter().all(|id| *id > 0)
                    })
            })
    }
}

pub fn initial(ctx: &Ctx<'_>, commander: Commander, request: Cs24002) -> Option<Sc24003> {
    if request.activity_id == 0 || request.mode > MAX_MODE {
        return Some(Sc24003 {
            result: RESULT_INVALID,
        });
    }
    let groups: Vec<ChallengeGroup> = request
        .group_list
        .iter()
        .map(|group| ChallengeGroup {
            id: group.id,
            ships: group.ship_list.clone(),
        })
        .collect();
    let ship_ids: Vec<u32> = groups
        .iter()
        .flat_map(|group| group.ships.iter().copied())
        .collect();
    let allowed_groups = [request.mode + 1, request.mode + 11];
    let snapshot = ctx.snapshot?;
    let owned_ships = snapshot.owned_ship_ids();
    if groups.is_empty()
        || groups
            .iter()
            .any(|group| !allowed_groups.contains(&group.id))
        || ship_ids.is_empty()
        || ship_ids
            .iter()
            .any(|id| *id == 0 || !owned_ships.contains(id))
    {
        return Some(Sc24003 {
            result: RESULT_INVALID,
        });
    }
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        let state = document
            .challenge2
            .get_or_insert_with(Challenge2State::default);
        state
            .runs
            .retain(|run| run.activity_id != request.activity_id);
        state.runs.push(ChallengeRun {
            activity_id: request.activity_id,
            mode: request.mode,
            groups,
        });
        Ok(())
    })?;
    Some(Sc24003 {
        result: match result {
            Ok(()) => 0,
            Err(StoreError::Rejected(code)) => code,
            Err(StoreError::Persist(_)) => RESULT_INVALID,
        },
    })
}

pub fn info(ctx: &Ctx<'_>, _commander: Commander, request: Cs24004) -> Option<Sc24005> {
    if request.activity_id == 0 {
        return Some(Sc24005 {
            result: RESULT_INVALID,
            current_challenge: Challengeinfo {
                season_max_score: 0,
                activity_max_score: 0,
                season_max_level: 0,
                activity_max_level: 0,
                season_id: 0,
                dungeon_id_list: Vec::new(),
                buff_list: Vec::new(),
            },
            user_challenge: Vec::new(),
        });
    }
    let runs = ctx.player_state?.read(Some(_commander.0), |document| {
        document
            .challenge2
            .as_ref()
            .map(|state| {
                state
                    .runs
                    .iter()
                    .filter(|run| run.activity_id == request.activity_id)
                    .cloned()
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    })?;
    let user_challenge = runs
        .into_iter()
        .map(|run| Userchallengeinfo {
            current_score: 0,
            level: 1,
            groupinc_list: {
                let mut groups: Vec<_> = run
                    .groups
                    .into_iter()
                    .map(|group| Groupinfoinchallenge {
                        id: group.id,
                        ships: group
                            .ships
                            .into_iter()
                            .map(|id| Shipinchallenge {
                                id,
                                hp_rant: FULL_HP,
                                ship_info: Shipinfo {
                                    id,
                                    template_id: 0,
                                    level: 1,
                                    exp: 0,
                                    equip_info_list: Vec::new(),
                                    energy: 0,
                                    state: 0,
                                    is_locked: 0,
                                    transform_list: Vec::new(),
                                    skill_id_list: Vec::new(),
                                    intimacy: 0,
                                    proficiency: 0,
                                    strength_list: Vec::new(),
                                    create_time: 0,
                                    skin_id: 0,
                                    propose: 0,
                                    name: None,
                                    change_name_timestamp: None,
                                    max_level: 1,
                                    common_flag: None,
                                    activity_npc: 0,
                                    meta_repair_list: Vec::new(),
                                    spweapon: None,
                                    skin_shadow_list: Vec::new(),
                                    char_random_flag: Vec::new(),
                                },
                            })
                            .collect(),
                        commanders: Vec::new(),
                    })
                    .collect();
                for id in [run.mode + 1, run.mode + 11] {
                    if !groups.iter().any(|group| group.id == id) {
                        groups.push(Groupinfoinchallenge {
                            id,
                            ships: Vec::new(),
                            commanders: Vec::new(),
                        });
                    }
                }
                groups
            },
            mode: run.mode,
            issl: 0,
            season_id: DEFAULT_SEASON,
            dungeon_id_list: DEFAULT_DUNGEONS.to_vec(),
            buff_list: Vec::new(),
        })
        .collect();
    Some(Sc24005 {
        result: 0,
        current_challenge: Challengeinfo {
            season_max_score: 0,
            activity_max_score: 0,
            season_max_level: 0,
            activity_max_level: 0,
            season_id: DEFAULT_SEASON,
            dungeon_id_list: DEFAULT_DUNGEONS.to_vec(),
            buff_list: Vec::new(),
        },
        user_challenge,
    })
}
