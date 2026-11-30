use crate::island::config::{DAY, IslandConfig, next_boundary};
use crate::network::router::{Commander, Ctx};
use crate::proto::*;
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const DROP_COUNT: u32 = 1;
const ISLAND_ITEM: u32 = 41;
const LIMIT: usize = 4096;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WildState {
    pub(crate) taken: BTreeMap<u32, u32>,
    signs: BTreeMap<u32, u32>,
}
impl WildState {
    pub(crate) fn valid(&self) -> bool {
        self.taken.len() <= LIMIT && self.signs.len() <= LIMIT
    }
}
macro_rules! packet {
    ($name:ident, $req:ty, $resp:ty, $id:expr) => {
        pub struct $name;
        impl crate::packet::Packet for $name {
            const REQUEST: u16 = $id;
            const RESPONSE: u16 = $id + 1;
            type Request = $req;
            type Response = $resp;
        }
    };
}
packet!(Gather, Cs21524, Sc21525, 21524);
packet!(GatherSign, Cs21526, Sc21527, 21526);
packet!(Collect, Cs21529, Sc21530, 21529);
packet!(CollectSign, Cs21531, Sc21532, 21531);

fn anchor(region: &str) -> u32 {
    match region {
        "CN" | "TW" => 16 * 3600,
        "EN" => 7 * 3600,
        _ => 15 * 3600,
    }
}
pub(crate) fn position(objects: &[u32], id: u32, until: u32) -> Option<u32> {
    (!objects.is_empty())
        .then(|| objects[((id as usize).wrapping_add((until / DAY) as usize)) % objects.len()])
}
pub(crate) fn visible(
    s: &Sc21201,
    c: &IslandConfig,
    row: &crate::island::config::WildGather,
    now: u32,
    region: &str,
) -> bool {
    (row.activity_id == 0
        || c.wild_activities
            .get(&row.activity_id)
            .is_some_and(|period| {
                period
                    .window(now, crate::island::shop::anchor(region))
                    .is_some()
            }))
        && (row.ability_id == 0 || s.island.public_data.ability_list.contains(&row.ability_id))
}
pub(crate) fn update<T>(
    ctx: &Ctx<'_>,
    commander: Commander,
    f: impl FnOnce(&mut Sc21201, &mut WildState, &IslandConfig, u32, &str) -> Option<T>,
) -> Option<Result<T, crate::player::store::StoreError<()>>> {
    let fallback = IslandConfig::default();
    let config = ctx.gamedata.map_or(&fallback, |d| &d.island);
    ctx.player_state?.write(Some(commander.0), |doc| {
        let mut snapshot = match &doc.island {
            Some(s) => Sc21201::decode(s.snapshot.as_slice()).map_err(|_| ())?,
            None => crate::island::snapshot::initial(commander.0, ctx.gamedata),
        };
        let mut wild = doc.island_wild.clone().unwrap_or_default();
        let result = f(
            &mut snapshot,
            &mut wild,
            config,
            ctx.clock.unix_seconds(),
            &doc.region,
        )
        .ok_or(())?;
        let saved = crate::island::snapshot::IslandState {
            snapshot: snapshot.encode_to_vec(),
        };
        if !saved.valid(commander.0) || !wild.valid() {
            return Err(());
        }
        doc.island = Some(saved);
        doc.island_wild = Some(wild);
        Ok(result)
    })
}
pub(crate) fn take(
    s: &mut Sc21201,
    wild: &mut WildState,
    c: &IslandConfig,
    now: u32,
    region: &str,
    id: u32,
) -> Option<Vec<Dropinfo>> {
    let row = c.wild_gathers.get(&id)?;
    if !visible(s, c, row, now, region)
        || row.object_list.is_empty()
        || wild.taken.get(&id).is_some_and(|t| *t > now)
    {
        return None;
    }
    let item: u32 = row.icon.rsplit_once("item_")?.1.parse().ok()?;
    let items = &mut s.island.private_data.as_mut()?.item_list;
    if let Some(entry) = items.iter_mut().find(|x| x.id == item) {
        entry.num += DROP_COUNT;
    } else {
        items.push(PbIslandItem {
            id: item,
            num: DROP_COUNT,
        });
    }
    wild.taken
        .insert(id, next_boundary(now, anchor(region), DAY));
    Some(vec![Dropinfo {
        r#type: ISLAND_ITEM,
        id: item,
        number: DROP_COUNT,
    }])
}
fn pick(s: &mut Sc21201, c: &IslandConfig, id: u32) -> Option<()> {
    let row = c.wild_fragments.get(&id)?;
    let collect = &mut s.island.private_data.as_mut()?.collect_sys;
    if row.object_list.is_empty()
        || row.task != 0
        || collect.finish_list.contains(&row.collection_id)
    {
        return None;
    }
    if !collect
        .collect_item
        .iter()
        .any(|x| x.id == row.collection_id)
    {
        collect.collect_item.push(PbIslandCollectItem {
            id: row.collection_id,
            had_fragment: vec![],
        });
    }
    let entry = collect
        .collect_item
        .iter_mut()
        .find(|x| x.id == row.collection_id)?;
    if entry.had_fragment.contains(&id) {
        return None;
    }
    entry.had_fragment.push(id);
    Some(())
}
pub fn gather(ctx: &Ctx<'_>, commander: Commander, req: Cs21524) -> Option<Sc21525> {
    let result = update(ctx, commander, |s, w, c, n, r| {
        (req.island_id == commander.0)
            .then_some(())
            .and_then(|_| take(s, w, c, n, r, req.gather_id))
    })?;
    Some(match result {
        Ok(drop_list) => Sc21525 {
            result: 0,
            drop_list,
        },
        Err(_) => Sc21525 {
            result: 1,
            drop_list: vec![],
        },
    })
}
pub fn collect(ctx: &Ctx<'_>, commander: Commander, req: Cs21529) -> Option<Sc21530> {
    let result = update(ctx, commander, |s, _, c, _, _| {
        (req.island_id == commander.0)
            .then_some(())
            .and_then(|_| pick(s, c, req.fragment_id))
    })?;
    Some(Sc21530 {
        result: u32::from(result.is_err()),
    })
}
pub fn gather_sign(ctx: &Ctx<'_>, commander: Commander, req: Cs21526) -> Option<Sc21527> {
    let result = update(ctx, commander, |_, w, c, _, _| {
        let row = c.wild_gathers.get(&req.gather_id)?;
        if req.island_id == 0 || row.show != 3 {
            return None;
        }
        w.signs.insert(req.gather_id, req.island_id);
        Some(())
    })?;
    Some(Sc21527 {
        result: u32::from(result.is_err()),
    })
}
pub fn collect_sign(ctx: &Ctx<'_>, commander: Commander, req: Cs21531) -> Option<Sc21532> {
    let result = update(ctx, commander, |_, w, c, _, _| {
        if req.island_id == 0 || c.wild_fragments.get(&req.fragment_id)?.show != 3 {
            return None;
        }
        w.signs.insert(req.fragment_id, req.island_id);
        Some(())
    })?;
    Some(Sc21532 {
        result: u32::from(result.is_err()),
    })
}
pub(crate) fn map(
    s: &Sc21201,
    w: &WildState,
    c: &IslandConfig,
    now: u32,
    region: &str,
    map_id: u32,
    reply: &mut Sc21214,
) {
    for (&id, row) in &c.wild_gathers {
        if !visible(s, c, row, now, region) {
            continue;
        }
        let until = w.taken.get(&id).copied().unwrap_or(0);
        if let Some(pos) = position(&row.object_list, id, until)
            && c.wild_objects.get(&pos).is_some_and(|o| o.map_id == map_id)
        {
            reply.gather_list.push(PbIslandWildGather {
                id,
                pos,
                state: u32::from(until > now),
                mark: 0,
                refresh_time: if until > now { until } else { 0 },
            });
        }
    }
    let Some(private) = &s.island.private_data else {
        return;
    };
    for (&id, row) in &c.wild_fragments {
        if row.task != 0
            || private.collect_sys.finish_list.contains(&row.collection_id)
            || private
                .collect_sys
                .collect_item
                .iter()
                .any(|x| x.id == row.collection_id && x.had_fragment.contains(&id))
        {
            continue;
        }
        if let Some(&pos) = row.object_list.first()
            && c.wild_objects.get(&pos).is_some_and(|o| o.map_id == map_id)
        {
            reply
                .fragment_list
                .push(PbIslandCollectFragment { id, pos, mark: 0 });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn island_wild_gather_and_fragment_flow() {
        let path = std::env::temp_dir().join(format!("shokaku-wild-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(path.join("island_wild_gather.json"), r#"{"1":{"ability_id":0,"activity_id":0,"icon":"IslandProps/item_2606","object_list":[100],"show":1}}"#).unwrap();
        std::fs::write(
            path.join("island_collect_fragment.json"),
            r#"{"2":{"collection_id":3,"task":0,"object_list":[101],"show":1}}"#,
        )
        .unwrap();
        std::fs::write(
            path.join("island_world_objects.json"),
            r#"{"100":{"mapId":9},"101":{"mapId":9}}"#,
        )
        .unwrap();
        let c = IslandConfig::load(&path).unwrap();
        let mut s = crate::island::snapshot::initial(7, None);
        let mut w = WildState::default();
        let mut reply = Sc21214::default();
        map(&s, &w, &c, 10, "JP", 9, &mut reply);
        assert_eq!(reply.gather_list.len(), 1);
        assert_eq!(reply.fragment_list.len(), 1);
        let drops = take(&mut s, &mut w, &c, 10, "JP", 1).unwrap();
        assert_eq!((drops[0].id, drops[0].number), (2606, 1));
        assert_eq!(s.island.private_data.as_ref().unwrap().item_list[0].num, 1);
        assert!(take(&mut s, &mut w, &c, 11, "JP", 1).is_none());
        pick(&mut s, &c, 2).unwrap();
        let mut reply = Sc21214::default();
        map(&s, &w, &c, 11, "JP", 9, &mut reply);
        assert_eq!(reply.gather_list[0].state, 1);
        assert!(reply.fragment_list.is_empty());
        let encoded = s.encode_to_vec();
        let decoded = Sc21201::decode(encoded.as_slice()).unwrap();
        assert_eq!(
            decoded
                .island
                .private_data
                .unwrap()
                .collect_sys
                .collect_item[0]
                .had_fragment,
            vec![2]
        );
        assert!(take(&mut s, &mut w, &c, 15 * 3600, "JP", 1).is_some());
        std::fs::remove_dir_all(path).unwrap();
    }
}
