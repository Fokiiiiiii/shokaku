use crate::{
    gm::command as gm,
    login::roster::Roster,
    network::router::{Ctx, Reply},
    player::document::PlayerDocument,
    player::gamedata::GameData,
    proto::{Sc11101, Shipinfo, Shipskill},
};
use prost::Message;

/// Finishes the retrofit of a ship. A ship whose equipment might not fit the
/// retrofitted slots is left as it is, so that no equipment is misplaced.
fn retrofit(data: &GameData, ship: &mut Shipinfo) -> Option<()> {
    let before = data.ship_template(ship.template_id)?;
    let nodes = &data.ship_trans(before.group_type)?.transform_list;
    let (mut transforms, target) =
        crate::ship::grant::max_transforms(data, before.group_type, nodes, ship.template_id)?;
    let after = data.ship_template(target)?;
    let slots = |template: &crate::player::gamedata::ShipTemplate| {
        [
            template.equip_1.clone(),
            template.equip_2.clone(),
            template.equip_3.clone(),
            template.equip_4.clone(),
            template.equip_5.clone(),
        ]
    };
    let moved = slots(before)
        .into_iter()
        .zip(slots(after))
        .zip(&ship.equip_info_list)
        .any(|((old, new), worn)| worn.id != 0 && old != new);
    if moved {
        return None;
    }
    let done: std::collections::BTreeSet<_> = transforms.iter().map(|row| row.id).collect();
    transforms.extend(
        ship.transform_list
            .iter()
            .filter(|row| !done.contains(&row.id))
            .cloned(),
    );
    ship.transform_list = transforms;
    if target != before.id {
        ship.skill_id_list.retain(|skill| {
            !before.buff_list.contains(&skill.skill_id) || after.buff_list.contains(&skill.skill_id)
        });
        ship.template_id = target;
    }
    Some(())
}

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
    let group = template.group_type;
    if data.is_meta(template.id) {
        ship.meta_repair_list = data.meta_repair_ids(template.id);
    } else if let Ok(strength) = crate::ship::grant::max_strength(data, template, group) {
        ship.strength_list = strength;
    }
    ship.template_id = template.id;
    if !data.is_meta(template.id) && !data.is_blueprint(group) {
        retrofit(data, ship);
    }
    let template = data.ship_template(ship.template_id)?;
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
        if let Some(progress) = doc.meta_ship_repairs.get_mut(&id) {
            progress.clone_from(&ship.meta_repair_list);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proto::EquipskinInfo;

    fn gamedata() -> GameData {
        let dir = std::env::temp_dir().join(format!("shokaku-ship-max-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for (name, value) in [
            ("gameset", "{}"),
            ("item_data_statistics", "{}"),
            (
                "skill_data_template",
                r#"{"11":{"max_level":10},"12":{"max_level":10}}"#,
            ),
            ("ship_skin_template", "{}"),
            (
                "ship_data_statistics",
                r#"{"101014":{"name":"a","nationality":1},"101094":{"name":"a","nationality":1},"2990014":{"name":"b","nationality":1}}"#,
            ),
            (
                "ship_data_template",
                r#"{
                    "101014":{"group_type":10101,"star":5,"energy":150,"strengthen_id":1,"buff_list":[11],"buff_list_display":[11],"equip_1":[1],"equip_2":[2]},
                    "101094":{"group_type":10101,"star":6,"energy":150,"strengthen_id":1,"buff_list":[12],"buff_list_display":[12],"equip_1":[1],"equip_2":[7]},
                    "2990014":{"group_type":299001,"star":6,"energy":150,"strengthen_id":299001}
                }"#,
            ),
            (
                "ship_data_group",
                r#"{"10101":{"group_type":10101},"299001":{"group_type":299001,"handbook_type":2}}"#,
            ),
            (
                "ship_data_strengthen",
                r#"{"1":{"durability":[1,2,3,4,5],"level_exp":[10,10,10,10,10]}}"#,
            ),
            (
                "ship_data_trans",
                r#"{"10101":{"group_id":10101,"transform_list":[[[2,1]],[[3,2]]]}}"#,
            ),
            (
                "transform_data_template",
                r#"{
                    "1":{"max_level":3,"effect":[{},{},{}],"edit_trans":[],"ship_id":[]},
                    "2":{"max_level":1,"effect":[{}],"edit_trans":[],"ship_id":[[101014,101094]]}
                }"#,
            ),
        ] {
            std::fs::write(dir.join(format!("{name}.json")), value).unwrap();
        }
        let data = GameData::load(&dir).unwrap();
        std::fs::remove_dir_all(dir).unwrap();
        data
    }

    fn ship(equipment: [u32; 2]) -> Shipinfo {
        Shipinfo {
            id: 1,
            template_id: 101014,
            equip_info_list: equipment
                .map(|id| EquipskinInfo { id, skin_id: 0 })
                .to_vec(),
            skill_id_list: vec![Shipskill {
                skill_id: 11,
                skill_lv: 1,
                skill_exp: 0,
            }],
            ..Default::default()
        }
    }

    #[test]
    fn a_maximized_ship_is_strengthened_and_retrofitted() {
        let data = gamedata();
        let mut ship = ship([501, 0]);
        maximize(&data, &mut ship, 125, 20_000).unwrap();
        assert_eq!(ship.template_id, 101094);
        let levels: Vec<_> = ship
            .transform_list
            .iter()
            .map(|t| (t.id, t.level))
            .collect();
        assert_eq!(levels, [(1, 3), (2, 1)]);
        let strength: Vec<_> = ship.strength_list.iter().map(|s| (s.id, s.exp)).collect();
        assert_eq!(strength, [(2, 10), (3, 20), (4, 30), (5, 40), (6, 50)]);
        let skills: Vec<_> = ship
            .skill_id_list
            .iter()
            .map(|s| (s.skill_id, s.skill_lv))
            .collect();
        assert_eq!(skills, [(12, 10)]);
        assert_eq!((ship.level, ship.intimacy), (125, 20_000));
        let once = ship.clone();
        maximize(&data, &mut ship, 125, 20_000).unwrap();
        assert_eq!(ship, once);
    }

    #[test]
    fn a_retrofit_that_changes_a_slot_in_use_is_left_out() {
        let data = gamedata();
        let mut ship = ship([501, 601]);
        maximize(&data, &mut ship, 125, 20_000).unwrap();
        assert_eq!(ship.template_id, 101014);
        assert!(ship.transform_list.is_empty());
        assert_eq!(ship.strength_list.len(), 5);
        assert_eq!(ship.equip_info_list[1].id, 601);
    }
}
