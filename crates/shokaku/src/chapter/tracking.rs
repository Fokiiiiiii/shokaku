use prost::Message;
use shokaku_core::proto::{
    Cellflag, Chaptercellinfo, Chaptercellpos, Cs13101, Currentchapterinfo, Groupinchapter,
    Sc13001, Sc13102, Shipinchapter,
};
use std::collections::BTreeSet;

pub struct Start;
impl crate::packet::Packet for Start {
    const REQUEST: u16 = 13101;
    const RESPONSE: u16 = 13102;
    type Request = Cs13101;
    type Response = Sc13102;
}

pub fn route(
    ctx: &crate::network::router::Ctx<'_>,
    _commander: crate::network::router::Commander,
    request: Cs13101,
) -> Option<Sc13102> {
    let snapshot = ctx.snapshot?;
    let campaign = Sc13001::decode(snapshot.payload(13001)?).ok()?;
    let template = ctx
        .gamedata
        .and_then(|data| data.world_config("chapter_template", request.id));
    let response = start_chapter(request, &campaign, template, ctx.clock.unix_seconds());
    if response.result != 0 {
        return Some(response);
    }
    let inventory = crate::inventory::ledger::Inventory::from_login(
        snapshot.payload(11003)?,
        snapshot.payload(15001)?,
    )?;
    let oil = template
        .and_then(|row| row.get("oil"))
        .and_then(serde_json::Value::as_u64)
        .unwrap_or(0);
    let saved = ctx.player_state?.write(Some(_commander.0), |doc| {
        let ledger = doc.inventory.clone().unwrap_or_default();
        let ledger = inventory
            .spend(
                &ledger,
                &[crate::inventory::ledger::Cost {
                    kind: crate::inventory::ledger::DropKind::Resource,
                    id: 4,
                    count: oil,
                }],
            )
            .ok();
        let Some(ledger) = ledger else {
            return Ok::<_, ()>(false);
        };
        doc.inventory = Some(ledger);
        Ok(true)
    })?;
    if !saved.ok()? {
        return Some(Sc13102 {
            result: 1,
            current_chapter: None,
        });
    }
    Some(response)
}

fn start_chapter(
    request: Cs13101,
    campaign: &Sc13001,
    template: Option<&serde_json::Value>,
    now: u32,
) -> Sc13102 {
    let fail = || Sc13102 {
        result: 1,
        current_chapter: None,
    };
    if request.id == 0
        || !campaign
            .chapter_list
            .iter()
            .any(|chapter| chapter.id == request.id)
    {
        return fail();
    }
    let Some(grids) = template
        .and_then(|row| row.get("grids"))
        .and_then(|value| value.as_array())
    else {
        return fail();
    };
    let mut cells = Vec::new();
    let mut born = Vec::new();
    let mut bosses = Vec::new();
    for grid in grids {
        let Some(grid) = grid.as_array() else {
            continue;
        };
        if grid.len() < 4 {
            continue;
        }
        let Some(row) = grid[0].as_u64().and_then(|value| u32::try_from(value).ok()) else {
            continue;
        };
        let Some(column) = grid[1].as_u64().and_then(|value| u32::try_from(value).ok()) else {
            continue;
        };
        let Some(kind) = grid[3].as_u64().and_then(|value| u32::try_from(value).ok()) else {
            continue;
        };
        let pos = Chaptercellpos { row, column };
        cells.push(Chaptercellinfo {
            pos: pos.clone(),
            discovered: None,
        });
        if kind == 1 {
            born.push(pos.clone());
        } else if kind == 8 {
            bosses.push(Cellflag {
                pos,
                flag_list: vec![0],
            });
        }
    }
    if cells.is_empty() || born.is_empty() {
        return fail();
    }
    cells.reverse();
    let ammo = template
        .and_then(|row| row.get("ammo_total"))
        .and_then(serde_json::Value::as_u64)
        .and_then(|value| u32::try_from(value).ok())
        .unwrap_or(0);
    let stage_time = template
        .and_then(|row| row.get("time"))
        .and_then(serde_json::Value::as_u64)
        .and_then(|value| u32::try_from(value).ok())
        .unwrap_or(0);
    let owned: BTreeSet<_> = campaign
        .fleet_list
        .iter()
        .flat_map(|fleet| fleet.main_team.iter())
        .flat_map(|team| team.ship_list.iter().copied())
        .collect();
    let mut used = BTreeSet::new();
    let mut group_list = Vec::new();
    for (index, team) in request.fleet.main_team.iter().enumerate() {
        if team.ship_list.is_empty()
            || team
                .ship_list
                .iter()
                .any(|id| !owned.contains(id) || !used.insert(*id))
        {
            return fail();
        }
        group_list.push(Groupinchapter {
            id: team.id,
            ship_list: team
                .ship_list
                .iter()
                .map(|id| Shipinchapter {
                    id: *id,
                    hp_rant: 10000,
                    buff_list: Vec::new(),
                })
                .collect(),
            pos: born.get(index).cloned().unwrap_or_else(|| born[0].clone()),
            loss_flag: 0,
            box_strategy_list: Vec::new(),
            ship_strategy_list: Vec::new(),
            strategy_ids: Vec::new(),
            bullet: ammo,
            start_pos: Chaptercellpos { row: 0, column: 0 },
            attach_list: Vec::new(),
            damage_level: 0,
            buff_list: Vec::new(),
            commander_list: Vec::new(),
            kill_count: 0,
            cmd_collection: None,
            bullet_max: ammo,
        });
    }
    if group_list.is_empty() {
        return fail();
    }
    Sc13102 {
        result: 0,
        current_chapter: Some(Currentchapterinfo {
            id: request.id,
            time: now
                .saturating_add(stage_time)
                .saturating_add(365 * 24 * 3600),
            cell_list: cells,
            main_group_list: group_list,
            ai_list: Vec::new(),
            escort_list: Vec::new(),
            round: 0,
            is_submarine_auto_attack: Some(1),
            operation_buff: Vec::new(),
            model_act_count: Some(0),
            buff_list: Vec::new(),
            loop_flag: request.loop_flag,
            extra_flag_list: Vec::new(),
            cell_flag_list: bosses,
            chapter_hp: 0,
            chapter_strategy_list: Vec::new(),
            kill_count: 0,
            init_ship_count: used.len() as u32,
            continuous_kill_count: 0,
            battle_statistics: Vec::new(),
            fleet_duties: request.fleet_duties,
            move_step_count: 0,
            submarine_group_list: Vec::new(),
            support_group_list: Vec::new(),
            start_time: now,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shokaku_core::proto::{Chapterinfo, FleetInfo, TeamInfo};

    #[test]
    fn starts_unlocked_chapter_with_owned_fleet() {
        let team = TeamInfo {
            id: 1,
            ship_list: vec![42],
            commander_main: None,
            commander_sub: None,
        };
        let campaign = Sc13001 {
            chapter_list: vec![Chapterinfo {
                id: 101,
                progress: 0,
                kill_boss_count: 0,
                kill_enemy_count: 0,
                take_box_count: 0,
                defeat_count: 0,
                today_defeat_count: 0,
                pass_count: 0,
            }],
            fleet_list: vec![FleetInfo {
                id: 1,
                main_team: vec![team.clone()],
                submarine_team: Vec::new(),
                support_team: Vec::new(),
            }],
            oil: 100,
            time_acc: 0,
            extra_time_max: 0,
            ..Default::default()
        };
        let response = start_chapter(
            Cs13101 {
                id: 101,
                fleet: FleetInfo {
                    id: 1,
                    main_team: vec![team],
                    submarine_team: Vec::new(),
                    support_team: Vec::new(),
                },
                operation_item: None,
                loop_flag: Some(1),
                fleet_duties: Vec::new(),
            },
            &campaign,
            Some(&serde_json::json!({"grids":[[0, 0, 1, 1]],"ammo_total":3,"time":600})),
            1000,
        );
        assert_eq!(response.result, 0);
        let current = response.current_chapter.unwrap();
        assert_eq!(current.id, 101);
        assert_eq!(current.start_time, 1000);
        assert_eq!(current.main_group_list[0].ship_list[0].id, 42);
        assert_eq!(current.loop_flag, Some(1));
    }

    #[test]
    fn rejects_locked_chapter_and_unowned_ship() {
        let response = start_chapter(
            Cs13101 {
                id: 101,
                fleet: FleetInfo {
                    id: 1,
                    main_team: vec![TeamInfo {
                        id: 1,
                        ship_list: vec![42],
                        commander_main: None,
                        commander_sub: None,
                    }],
                    submarine_team: Vec::new(),
                    support_team: Vec::new(),
                },
                operation_item: None,
                loop_flag: None,
                fleet_duties: Vec::new(),
            },
            &Sc13001::default(),
            None,
            1000,
        );
        assert_eq!(response.result, 1);
        assert!(response.current_chapter.is_none());
    }
}
