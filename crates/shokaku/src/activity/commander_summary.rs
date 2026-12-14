use super::active_activity::activity;
use crate::{
    login::roster::Roster,
    network::router::{Commander, Ctx},
    proto::{self, Activityinfo, Shipinfo},
};
use prost::Message;
use serde_json::Value;
use std::collections::BTreeMap;

const TYPE_SUMMARY: u64 = 38;
fn empty_summary() -> proto::Sc26022 {
    proto::Sc26022 {
        result: 1,
        register_date: 0,
        guild_name: String::new(),
        chapter_id: 0,
        marry_number: 0,
        medal_number: 0,
        furniture_number: 0,
        furniture_worth: 0,
        character_id: 0,
        first_lady_id: 0,
        first_lady_name: String::new(),
        first_lady_time: 0,
        first_online: 0,
        world_max_task: 0,
        collect_num: 0,
        combat: 0,
        ship_num_total: 0,
        ship_num_120: 0,
        ship_num_125: 0,
        love200_num: 0,
        skin_num: 0,
        skin_ship_num: 0,
    }
}

fn secretary_template_id(ship_id: u32, ships: &[Shipinfo]) -> Option<u32> {
    ships
        .iter()
        .find(|ship| ship.id == ship_id)
        .map(|ship| ship.template_id)
}

fn summary_character_id(
    saved_secretary: Option<u32>,
    profile_secretary: Option<u32>,
    display_icon: u32,
    ships: &[Shipinfo],
    historical_templates: &[u32],
    default_template: Option<u32>,
) -> u32 {
    saved_secretary
        .and_then(|id| secretary_template_id(id, ships))
        .or_else(|| profile_secretary.and_then(|id| secretary_template_id(id, ships)))
        .or_else(|| {
            (display_icon != 0
                && (ships.iter().any(|ship| ship.template_id == display_icon)
                    || historical_templates.contains(&display_icon)))
            .then_some(display_icon)
        })
        .or_else(|| ships.first().map(|ship| ship.template_id))
        .or_else(|| historical_templates.first().copied())
        .or(default_template)
        .unwrap_or_default()
}

fn enrolled_summary_activity(
    ctx: &Ctx<'_>,
    doc: &crate::player::document::PlayerDocument,
    id: u32,
) -> bool {
    let Some(state) = doc.activity_permanent.as_ref() else {
        return false;
    };
    if !state.running.contains(&id)
        || !ctx.gamedata.is_some_and(|data| {
            data.world_config("activity_template", id)
                .and_then(|template| template.get("type"))
                .and_then(Value::as_u64)
                == Some(TYPE_SUMMARY)
        })
    {
        return false;
    }
    state
        .fleets
        .get(&id)
        .and_then(|bytes| Activityinfo::decode(bytes.as_slice()).ok())
        .is_some_and(|info| info.stop_time > ctx.clock.unix_seconds())
}

pub fn summary(ctx: &Ctx<'_>, commander: Commander, req: proto::Cs26021) -> Option<proto::Sc26022> {
    let (snapshot, state) = (ctx.snapshot?, ctx.player_state?);
    let document = state.read(Some(commander.0), Clone::clone)?;
    if activity(ctx, req.act_id).is_none_or(|(kind, _, _)| kind != TYPE_SUMMARY)
        && !enrolled_summary_activity(ctx, &document, req.act_id)
    {
        return Some(empty_summary());
    }
    let base = proto::Sc11003::decode(snapshot.payload(11003)?).ok()?;
    let ship_statistics = snapshot
        .payload(17001)
        .and_then(|payload| proto::Sc17001::decode(payload).ok());
    let mut dorm = crate::backyard::dorm_state::read_snapshot(ctx, &document)?;
    if let Some(data) = ctx.gamedata {
        crate::backyard::dorm_state::add_starter_furniture(&mut dorm, data);
    }
    let chapters = snapshot
        .payload(13001)
        .and_then(|payload| proto::Sc13001::decode(payload).ok())
        .map(|chapters| {
            chapters
                .chapter_list
                .iter()
                .filter(|chapter| chapter.pass_count > 0)
                .map(|chapter| chapter.id)
                .max()
                .unwrap_or_default()
        })
        .unwrap_or_default();
    let saved_chapter = document
        .chapter_progress
        .iter()
        .filter_map(|(&id, bytes)| {
            proto::Chapterinfo::decode(bytes.as_slice())
                .ok()
                .filter(|chapter| chapter.pass_count > 0)
                .map(|_| id)
        })
        .max()
        .unwrap_or_default();
    let roster = Roster::new(snapshot, ctx.grant, &document);
    let mut ships = Vec::new();
    for id in roster.owned_ids() {
        if let Some(ship) = roster.effective_ship(*id) {
            ships.push(ship);
        }
    }
    let married = ships.iter().filter(|ship| ship.propose != 0).count() as u32;
    let first = ships
        .iter()
        .filter(|ship| ship.propose != 0)
        .min_by_key(|ship| ship.propose);
    let furniture_worth = dorm
        .furniture_id_list
        .iter()
        .filter_map(|furniture| {
            let comfort = ctx
                .gamedata?
                .backyard_config("furniture_data_template", furniture.id)?
                .get("comfortable")?
                .as_u64()?;
            Some(comfort.saturating_mul(u64::from(furniture.count)))
        })
        .fold(0u64, u64::saturating_add)
        .min(u64::from(u32::MAX)) as u32;
    let mut collected_groups = ship_statistics
        .iter()
        .flat_map(|statistics| statistics.ship_info_list.iter().map(|ship| ship.id))
        .collect::<std::collections::BTreeSet<_>>();
    if let Some(collection) = &document.ship_collection {
        collected_groups.extend(collection.awards.keys().copied());
        collected_groups.extend(
            collection
                .discussions
                .iter()
                .map(|discussion| discussion.ship_group_id),
        );
    }
    let mut template_by_group = BTreeMap::new();
    if let Some(data) = ctx.gamedata {
        for template in data.ship_templates() {
            template_by_group
                .entry(template.group_type)
                .or_insert(template.id);
        }
        collected_groups.extend(ships.iter().filter_map(|ship| {
            data.ship_template(ship.template_id)
                .map(|template| template.group_type)
        }));
    }
    let collect_num = collected_groups.len().min(u32::MAX as usize) as u32;
    let historical_templates: Vec<u32> = collected_groups
        .iter()
        .filter_map(|group| template_by_group.get(group).copied())
        .collect();
    let default_template = ctx
        .gamedata
        .and_then(|data| data.ship_templates().next().map(|template| template.id));
    let guild_name = document
        .guild
        .as_ref()
        .map(|guild| guild.name.clone())
        .or_else(|| {
            document
                .guild_info
                .as_deref()
                .and_then(|bytes| proto::Sc60000::decode(bytes).ok())
                .map(|guild| guild.guild.base.name)
        })
        .unwrap_or_default();
    let world_max_task = document
        .world
        .as_ref()
        .into_iter()
        .flat_map(|world| &world.tasks)
        .filter(|task| task.submit_time != 0)
        .map(|task| task.id)
        .max()
        .unwrap_or_default();
    Some(proto::Sc26022 {
        result: 0,
        register_date: base.register_time,
        guild_name,
        chapter_id: chapters.max(saved_chapter),
        marry_number: married,
        medal_number: base.medal_id.len().min(u32::MAX as usize) as u32,
        furniture_number: dorm
            .furniture_id_list
            .iter()
            .fold(0u32, |total, furniture| {
                total.saturating_add(furniture.count)
            }),
        furniture_worth,
        character_id: summary_character_id(
            document
                .main_tutorial
                .as_ref()
                .and_then(|tutorial| tutorial.secretaries.first())
                .map(|secretary| secretary.ship_id),
            base.character.first().map(|secretary| secretary.key),
            base.display.as_ref().map_or(0, |display| display.icon),
            &ships,
            &historical_templates,
            default_template,
        ),
        first_lady_id: first.map_or(0, |ship| ship.template_id),
        first_lady_name: first.and_then(|ship| ship.name.clone()).unwrap_or_default(),
        first_lady_time: first.map_or(0, |ship| ship.propose),
        first_online: base.register_time,
        world_max_task,
        collect_num,
        combat: 0,
        ship_num_total: ships.len() as u32,
        ship_num_120: ships.iter().filter(|ship| ship.level >= 120).count() as u32,
        ship_num_125: ships.iter().filter(|ship| ship.level >= 125).count() as u32,
        love200_num: ships.iter().filter(|ship| ship.intimacy >= 20_000).count() as u32,
        skin_num: (document.ship_skins.len()
            + document
                .ship_rows
                .values()
                .filter(|r| r.skin_changed)
                .count()) as u32,
        skin_ship_num: (document.ship_skins.len()
            + document
                .ship_rows
                .values()
                .filter(|r| r.skin_changed)
                .count()) as u32,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_prefers_persisted_or_profile_secretary_and_falls_back_safely() {
        let ships = [
            Shipinfo {
                id: 1,
                template_id: 10103,
                ..Default::default()
            },
            Shipinfo {
                id: 2,
                template_id: 20201,
                ..Default::default()
            },
        ];

        assert_eq!(
            summary_character_id(Some(2), None, 0, &ships, &[], None),
            20201
        );
        assert_eq!(
            summary_character_id(Some(2), Some(1), 10103, &ships, &[], None),
            20201
        );
        assert_eq!(
            summary_character_id(None, Some(1), 0, &ships, &[], None),
            10103
        );
        assert_eq!(
            summary_character_id(None, None, 20201, &ships, &[], None),
            20201
        );
        assert_eq!(
            summary_character_id(Some(99999), None, 0, &ships, &[], None),
            10103
        );
        assert_eq!(
            summary_character_id(None, None, 0, &[], &[30301], None),
            30301
        );
        assert_eq!(
            summary_character_id(None, None, 0, &[], &[], Some(40401)),
            40401
        );
    }
}
