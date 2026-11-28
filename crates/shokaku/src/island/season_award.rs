use crate::proto::{Cs21022, Dropinfo, PbFurniture, PbIslandItem, Sc21023, Sc21201};
use prost::Message;

pub struct SeasonAward;

impl crate::packet::Packet for SeasonAward {
    const REQUEST: u16 = 21022;
    const RESPONSE: u16 = 21023;
    type Request = Cs21022;
    type Response = Sc21023;
}

fn claim(
    snapshot: &mut Sc21201,
    config: &crate::island::config::IslandConfig,
    target: u32,
    now: u32,
) -> Option<Vec<Dropinfo>> {
    let private = snapshot.island.private_data.as_mut()?;
    let season = config.seasons.get(&private.season.id)?;
    if season.target.len() != season.ptaward_display.len() {
        return None;
    }
    let selected: Vec<_> = season
        .target
        .iter()
        .zip(&season.ptaward_display)
        .filter(|(pt, _)| {
            (target == 0 || **pt == target)
                && **pt <= private.season.pt
                && !private.season.fetch_list.contains(pt)
        })
        .map(|(pt, reward)| (*pt, *reward))
        .collect();
    if selected.is_empty() {
        return None;
    }
    let mut updated = private.clone();
    let mut drops = Vec::new();
    for (pt, [kind, id, number]) in selected {
        if id == 0 || number == 0 {
            return None;
        }
        match kind {
            41 => {
                if let Some(item) = updated.item_list.iter_mut().find(|item| item.id == id) {
                    item.num = item.num.checked_add(number)?;
                } else {
                    updated.item_list.push(PbIslandItem { id, num: number });
                }
            }
            45 => {
                if let Some(item) = updated.furniture_list.iter_mut().find(|item| item.id == id) {
                    item.count = item.count.checked_add(number)?;
                } else {
                    updated.furniture_list.push(PbFurniture {
                        id,
                        count: number,
                        time: now,
                    });
                }
            }
            _ => return None,
        }
        updated.season.fetch_list.push(pt);
        drops.push(Dropinfo {
            r#type: kind,
            id,
            number,
        });
    }
    *private = updated;
    Some(drops)
}

pub fn route(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: Cs21022,
) -> Option<Sc21023> {
    let config = &ctx.gamedata?.island;
    let now = ctx.clock.unix_seconds();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut snapshot = match &doc.island {
            Some(saved) => Sc21201::decode(saved.snapshot.as_slice()).map_err(|_| ())?,
            None => crate::island::snapshot::initial(commander.0, ctx.gamedata),
        };
        let drops = claim(&mut snapshot, config, request.target_pt, now).ok_or(())?;
        let saved = crate::island::snapshot::IslandState {
            snapshot: snapshot.encode_to_vec(),
        };
        if !saved.valid(commander.0) {
            return Err(());
        }
        doc.island = Some(saved);
        Ok(drops)
    })?;
    Some(match result {
        Ok(drop_list) => Sc21023 {
            result: 0,
            drop_list,
        },
        Err(_) => Sc21023 {
            result: 1,
            drop_list: vec![],
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn season_award_claims_reached_thresholds_once_and_persists_items() {
        let path = std::env::temp_dir().join(format!("season-award-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(path.join("island_season.json"), r#"{"5":{"time":"always","shop_id":[],"target":[100,200,300],"ptaward_display":[[41,1,2],[45,2,3],[41,1,4]]}}"#).unwrap();
        let config = crate::island::config::IslandConfig::load(&path).unwrap();
        let mut snapshot = crate::island::snapshot::initial(1, None);
        snapshot.island.private_data.as_mut().unwrap().season.pt = 200;
        assert!(claim(&mut snapshot, &config, 300, 42).is_none());
        assert_eq!(claim(&mut snapshot, &config, 0, 42).unwrap().len(), 2);
        let private = snapshot.island.private_data.as_ref().unwrap();
        assert_eq!(private.season.fetch_list, vec![100, 200]);
        assert_eq!(private.item_list[0].num, 2);
        assert_eq!(private.furniture_list[0].count, 3);
        assert!(claim(&mut snapshot, &config, 100, 42).is_none());
        std::fs::remove_dir_all(path).unwrap();
    }
}
