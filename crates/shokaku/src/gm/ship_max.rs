use crate::{
    gm::command as gm,
    login::roster::Roster,
    network::router::{Ctx, Reply},
    player::document::PlayerDocument,
    player::gamedata::GameData,
    proto::{Sc11101, Shipinfo, Shipskill},
};
use prost::Message;

fn maximize(data: &GameData, ship: &mut Shipinfo, level: u32, intimacy: u32) -> Option<()> {
    let mut template = data.ship_template(ship.template_id)?;
    for _ in 0..4 {
        let next = data
            .ship_breakout(template.id)
            .and_then(|row| row.breakout_id)
            .filter(|id| *id > 0)
            .or_else(|| {
                data.meta_breakout_row(template.id)
                    .and_then(|row| row.get("breakout_id")?.as_u64())
                    .and_then(|id| u32::try_from(id).ok())
            })
            .and_then(|id| data.ship_template(id))
            .filter(|next| next.id != template.id);
        let Some(next) = next else { break };
        template = next;
    }
    ship.template_id = template.id;
    ship.level = level;
    ship.max_level = level;
    ship.exp = 0;
    ship.intimacy = intimacy;
    for id in &template.buff_list_display {
        if !ship.skill_id_list.iter().any(|skill| skill.skill_id == *id) {
            ship.skill_id_list.push(Shipskill {
                skill_id: *id,
                skill_lv: 1,
                skill_exp: 0,
            });
        }
    }
    for skill in &mut ship.skill_id_list {
        if let Some(config) = data.skill(skill.skill_id) {
            skill.skill_lv = config.max_level;
            skill.skill_exp = 0;
        }
    }
    Some(())
}

pub(crate) fn run(
    ctx: &Ctx<'_>,
    doc: &mut PlayerDocument,
    key: &str,
) -> Result<Reply<Sc11101>, &'static str> {
    if key.is_empty() {
        return Err(gm::invalid(ctx));
    }
    let unavailable = || gm::unavailable(ctx);
    let data = ctx.gamedata.ok_or_else(unavailable)?;
    let snapshot = ctx.snapshot.ok_or_else(unavailable)?;
    let level = data.max_ship_level().ok_or_else(unavailable)?;
    let intimacy = data.max_intimacy().ok_or_else(unavailable)?;
    let id = key.parse::<u32>().ok();
    let all = key.eq_ignore_ascii_case("all");
    let key = key.to_lowercase();
    let roster = Roster::new(snapshot, ctx.grant, doc);
    let by_instance = id.filter(|id| roster.owned_ids().contains(id));
    let mut matches = Vec::new();
    for &id_owned in roster.owned_ids() {
        if by_instance.is_some_and(|id| id != id_owned) {
            continue;
        }
        let Some(bytes) = roster
            .ship_bytes(id_owned)
            .and_then(|bytes| crate::login::snapshot::normalize_snapshot_ship(&bytes))
        else {
            continue;
        };
        let Ok(mut ship) = Shipinfo::decode(bytes.as_slice()) else {
            continue;
        };
        if !all
            && by_instance.is_none()
            && !id.is_some_and(|id| {
                id == ship.template_id
                    || data
                        .ship_template(ship.template_id)
                        .is_some_and(|template| template.group_type == id)
            })
            && !data
                .ship_statistics(ship.template_id)
                .is_some_and(|row| gm::normalize(&row.name).to_lowercase() == key)
            && !ship
                .name
                .as_deref()
                .is_some_and(|name| gm::normalize(name).to_lowercase() == key)
        {
            continue;
        }
        if maximize(data, &mut ship, level, intimacy).is_some() {
            matches.push(ship);
        }
    }
    if matches.is_empty() {
        return Ok(gm::name_matches(ctx, &[], 1));
    }
    if !all && matches.len() > 1 {
        let names = matches
            .iter()
            .map(|ship| {
                (
                    ship.id,
                    data.ship_statistics(ship.template_id)
                        .map_or("", |row| row.name.as_str()),
                )
            })
            .collect::<Vec<_>>();
        return Ok(gm::name_matches(ctx, &names, 1));
    }
    for ship in &matches {
        let id = ship.id;
        let bytes = ship.encode_to_vec();
        doc.advance_ship(id, bytes.clone())
            .ok_or_else(|| gm::unavailable(ctx))?;
        if let Some(progress) = doc.ship_development.get_mut(&id) {
            *progress = bytes.clone();
        }
        if let Some(progress) = doc.meta_ship_updates.get_mut(&id) {
            *progress = bytes.clone();
        }
        if let Some(progress) = doc.ship_max_level_updates.get_mut(&id) {
            *progress = level;
        }
        if let Some(bay) = doc.academy.as_mut()
            && let Some(progress) = bay.ship_updates.get_mut(&id)
        {
            *progress = bytes;
        }
        if let Some(progress) = doc
            .backyard
            .as_mut()
            .and_then(|backyard| backyard.ship_intimacy.get_mut(&id))
        {
            *progress = intimacy;
        }
    }
    let label = gm::localized(
        ctx,
        [
            "最大まで育成しました。再ログインで反映されます",
            "Maximized. Relog to apply",
            "已提升至上限。重新登录后生效",
            "已提升至上限。重新登入後生效",
            "최대치로 육성했습니다. 다시 로그인하면 적용됩니다",
        ],
    );
    Ok(gm::response(0, format!("{label} ({})", matches.len())))
}
