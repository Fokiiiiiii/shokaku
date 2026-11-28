use crate::proto::{Cs21010, Dropinfo, PbIslandItem, Sc21011, Sc21201};
use prost::Message;

pub struct IslandProsperity;

impl crate::packet::Packet for IslandProsperity {
    const REQUEST: u16 = 21010;
    const RESPONSE: u16 = 21011;
    type Request = Cs21010;
    type Response = Sc21011;
}

fn claim(
    snapshot: &mut Sc21201,
    config: &crate::island::config::IslandConfig,
    level: u32,
) -> Option<Vec<Dropinfo>> {
    let reward = config.prosperity.get(&level)?;
    let public = &snapshot.island.public_data;
    if public.prosperity < reward.prosperity || public.prosperity_rewarded.contains(&level) {
        return None;
    }
    let mut items = snapshot.island.private_data.as_ref()?.item_list.clone();
    let mut drops = Vec::new();
    for &[kind, id, count] in &reward.award_display {
        if kind != 41 || id == 0 || count == 0 {
            return None;
        }
        if let Some(item) = items.iter_mut().find(|item| item.id == id) {
            item.num = item.num.checked_add(count)?;
        } else {
            items.push(PbIslandItem { id, num: count });
        }
        drops.push(Dropinfo {
            r#type: kind,
            id,
            number: count,
        });
    }
    snapshot.island.private_data.as_mut()?.item_list = items;
    snapshot.island.public_data.prosperity_rewarded.push(level);
    Some(drops)
}

pub fn route(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: Cs21010,
) -> Option<Sc21011> {
    let failure = || Sc21011 {
        ret: 1,
        drop_list: Vec::new(),
    };
    let Some(config) = ctx.gamedata.map(|data| &data.island) else {
        return Some(failure());
    };
    let state = ctx.player_state?;
    let result = state.write(Some(commander.0), |doc| {
        let mut snapshot = match &doc.island {
            Some(saved) => Sc21201::decode(saved.snapshot.as_slice()).map_err(|_| ())?,
            None => crate::island::snapshot::initial(commander.0, ctx.gamedata),
        };
        let drops = claim(&mut snapshot, config, request.level).ok_or(())?;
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
        Ok(drop_list) => Sc21011 { ret: 0, drop_list },
        Err(_) => failure(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prosperity_claim_checks_threshold_and_is_atomic() {
        let path = std::env::temp_dir().join(format!("island-prosperity-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(
            path.join("island_prosperity.json"),
            r#"{"1":{"prosperity":300,"award_display":[[41,1,200]]}}"#,
        )
        .unwrap();
        let config = crate::island::config::IslandConfig::load(&path).unwrap();
        let mut snapshot = crate::island::snapshot::initial(1, None);
        snapshot.island.public_data.prosperity = 299;
        assert!(claim(&mut snapshot, &config, 1).is_none());
        snapshot.island.public_data.prosperity = 300;
        assert!(claim(&mut snapshot, &config, 2).is_none());
        assert_eq!(claim(&mut snapshot, &config, 1).unwrap()[0].number, 200);
        assert!(claim(&mut snapshot, &config, 1).is_none());
        assert_eq!(snapshot.island.private_data.unwrap().item_list[0].num, 200);
        std::fs::remove_dir_all(path).unwrap();
    }
}
