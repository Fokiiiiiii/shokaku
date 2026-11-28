use crate::proto::{Cs21000, Dropinfo, PbIslandItem, Sc21001, Sc21201};
use prost::Message;

pub struct IslandUpgrade;

impl crate::packet::Packet for IslandUpgrade {
    const REQUEST: u16 = 21000;
    const RESPONSE: u16 = 21001;
    type Request = Cs21000;
    type Response = Sc21001;
}

fn upgrade(
    snapshot: &mut Sc21201,
    config: &crate::island::config::IslandConfig,
) -> Option<Vec<Dropinfo>> {
    let public = &snapshot.island.public_data;
    let level = config.levels.get(&public.level)?;
    let next = public.level.checked_add(1)?;
    config.levels.get(&next)?;
    if level.island_exp == 0 || public.exp < level.island_exp {
        return None;
    }
    let mut items = snapshot.island.private_data.as_ref()?.item_list.clone();
    let mut drops = Vec::new();
    for [id, count] in &level.island_level_award {
        if *id == 0 || *count == 0 {
            return None;
        }
        if let Some(item) = items.iter_mut().find(|item| item.id == *id) {
            item.num = item.num.checked_add(*count)?;
        } else {
            items.push(PbIslandItem {
                id: *id,
                num: *count,
            });
        }
        drops.push(Dropinfo {
            r#type: 41,
            id: *id,
            number: *count,
        });
    }
    snapshot.island.private_data.as_mut()?.item_list = items;
    snapshot.island.public_data.exp -= level.island_exp;
    snapshot.island.public_data.level = next;
    Some(drops)
}

pub fn route(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: Cs21000,
) -> Option<Sc21001> {
    let failure = || Sc21001 {
        ret: 1,
        drop_list: Vec::new(),
    };
    if request.r#type != 0 {
        return Some(failure());
    }
    let Some(config) = ctx.gamedata.map(|data| &data.island) else {
        return Some(failure());
    };
    let state = ctx.player_state?;
    let result = state.write(Some(commander.0), |doc| {
        let mut snapshot = match &doc.island {
            Some(saved) => Sc21201::decode(saved.snapshot.as_slice()).map_err(|_| ())?,
            None => crate::island::snapshot::initial(commander.0, ctx.gamedata),
        };
        let drops = upgrade(&mut snapshot, config).ok_or(())?;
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
        Ok(drop_list) => Sc21001 { ret: 0, drop_list },
        Err(_) => failure(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn island_upgrade_experience_and_awards_are_atomic() {
        let path = std::env::temp_dir().join(format!("island-upgrade-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(
            path.join("island_level.json"),
            r#"{"1":{"island_exp":50,"island_level_award":[[42,3]]},"2":{"island_exp":100}}"#,
        )
        .unwrap();
        let config = crate::island::config::IslandConfig::load(&path).unwrap();
        let mut snapshot = crate::island::snapshot::initial(1, None);
        snapshot.island.public_data.exp = 49;
        assert!(upgrade(&mut snapshot, &config).is_none());
        assert_eq!(snapshot.island.public_data.level, 1);
        snapshot.island.public_data.exp = 70;
        let drops = upgrade(&mut snapshot, &config).unwrap();
        assert_eq!(
            (
                snapshot.island.public_data.level,
                snapshot.island.public_data.exp
            ),
            (2, 20)
        );
        assert_eq!((drops[0].id, drops[0].number), (42, 3));
        assert_eq!(
            snapshot.island.private_data.as_ref().unwrap().item_list[0].num,
            3
        );
        assert!(upgrade(&mut snapshot, &config).is_none());
        std::fs::remove_dir_all(path).unwrap();
    }
}
