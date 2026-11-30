use crate::network::router::{Commander, Ctx};
use crate::proto::*;

macro_rules! packet {
    ($name:ident, $request:ty, $response:ty, $id:expr) => {
        pub struct $name;
        impl crate::packet::Packet for $name {
            const REQUEST: u16 = $id;
            const RESPONSE: u16 = $id + 1;
            type Request = $request;
            type Response = $response;
        }
    };
}
packet!(Fishing, Cs21060, Sc21061, 21060);
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cast {
    pub island_id: u32,
    pub point_id: u32,
    pub fish_id: u32,
    pub weight: u32,
    pub gold_state: u32,
}

const FISH_WEIGHT_FACTOR: u32 = 900;

fn choose_fish(c: &crate::island::config::IslandConfig, seed: u32) -> Option<(u32, u32)> {
    let index = seed as usize % c.fish.len().max(1);
    let (&id, fish) = c.fish.iter().nth(index)?;
    Some((id, fish.hard * FISH_WEIGHT_FACTOR))
}

pub fn fishing(ctx: &Ctx<'_>, commander: Commander, req: Cs21060) -> Option<Sc21061> {
    let c = &ctx.gamedata?.island;
    let result = if req.island_id == commander.0 && c.fish_points.contains_key(&req.point_id) {
        {
            let mut bytes = [0; 4];
            getrandom::fill(&mut bytes).ok()?;
            choose_fish(c, u32::from_ne_bytes(bytes))
        }
        .and_then(|(fish_id, weight)| {
            let cast = Cast {
                island_id: req.island_id,
                point_id: req.point_id,
                fish_id,
                weight,
                gold_state: 0,
            };
            ctx.player_state?
                .write(Some(commander.0), |doc| {
                    doc.island_cast = Some(cast);
                    Ok::<_, ()>(())
                })?
                .ok()?;
            Some(Sc21061 {
                result: 0,
                fish_id,
                weight,
                gold_state: 0,
            })
        })
    } else {
        None
    };
    Some(result.unwrap_or(Sc21061 {
        result: 1,
        fish_id: 0,
        weight: 0,
        gold_state: 0,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn island_fishing_selects_configured_fish() {
        let path = std::env::temp_dir().join(format!("island-extra-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(
            path.join("island_fish.json"),
            r#"{"5001":{"hard":1},"5002":{"hard":2}}"#,
        )
        .unwrap();
        let config = crate::island::config::IslandConfig::load(&path).unwrap();
        assert_eq!(choose_fish(&config, 0), Some((5001, 900)));
        assert_eq!(choose_fish(&config, 1), Some((5002, 1800)));
        std::fs::remove_dir_all(path).unwrap();
    }
}
