use prost::Message;
use serde::{Deserialize, Deserializer, Serialize};
use shokaku_core::proto::{Cs13111, FleetInfo, Sc13001, Sc13112};

const MAX_FLEETS: usize = 4096;
const MAX_FLEET_BYTES: usize = 4096;

pub struct RemoveShip;
impl crate::packet::Packet for RemoveShip {
    const REQUEST: u16 = 13111;
    const RESPONSE: u16 = 13112;
    type Request = Cs13111;
    type Response = Sc13112;
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EliteFleets {
    #[serde(deserialize_with = "deserialize_fleets")]
    pub(crate) fleets: Vec<Vec<u8>>,
}

fn deserialize_fleets<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<Vec<u8>>, D::Error> {
    let fleets = Vec::<Vec<u8>>::deserialize(d)?;
    if fleets.len() > MAX_FLEETS
        || fleets.iter().any(|bytes| {
            bytes.len() > MAX_FLEET_BYTES || FleetInfo::decode(bytes.as_slice()).is_err()
        })
    {
        return Err(serde::de::Error::custom("invalid elite fleets"));
    }
    Ok(fleets)
}

fn remove(fleets: &mut [FleetInfo], ship_id: u32) {
    for fleet in fleets {
        for team in fleet
            .main_team
            .iter_mut()
            .chain(&mut fleet.submarine_team)
            .chain(&mut fleet.support_team)
        {
            team.ship_list.retain(|id| *id != ship_id);
        }
    }
}

pub fn project(payload: &[u8], state: &EliteFleets) -> Option<Vec<u8>> {
    let mut message = Sc13001::decode(payload).ok()?;
    apply(&mut message, state)?;
    Some(message.encode_to_vec())
}

pub(crate) fn apply(message: &mut Sc13001, state: &EliteFleets) -> Option<()> {
    message.fleet_list = state
        .fleets
        .iter()
        .map(|bytes| FleetInfo::decode(bytes.as_slice()).ok())
        .collect::<Option<_>>()?;
    Some(())
}

pub(crate) fn update(
    current: Option<&EliteFleets>,
    snapshot: Option<Sc13001>,
    formation: u32,
    mut fleet: FleetInfo,
) -> Option<EliteFleets> {
    if formation == 0 {
        return None;
    }
    let mut fleets = current
        .map(|state| state.fleets.clone())
        .unwrap_or_else(|| {
            snapshot
                .into_iter()
                .flat_map(|packet| packet.fleet_list)
                .map(|fleet| fleet.encode_to_vec())
                .collect()
        });
    fleet.id = formation;
    fleets.retain(|bytes| {
        FleetInfo::decode(bytes.as_slice()).is_ok_and(|entry| entry.id != formation)
    });
    fleets.push(fleet.encode_to_vec());
    (fleets.len() <= MAX_FLEETS && fleets.iter().all(|bytes| bytes.len() <= MAX_FLEET_BYTES))
        .then_some(EliteFleets { fleets })
}

pub fn route(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: Cs13111,
) -> Option<Sc13112> {
    let snapshot = Sc13001::decode(ctx.snapshot?.frame(13001)?.payload.as_slice()).ok()?;
    ctx.player_state?
        .write(Some(commander.0), |doc| {
            let mut fleets = if let Some(state) = &doc.chapter_elite {
                state
                    .fleets
                    .iter()
                    .map(|bytes| FleetInfo::decode(bytes.as_slice()).ok())
                    .collect::<Option<Vec<_>>>()
                    .ok_or(())?
            } else {
                snapshot.fleet_list.clone()
            };
            remove(&mut fleets, request.ship_id);
            let encoded: Vec<_> = fleets.iter().map(Message::encode_to_vec).collect();
            if encoded.len() > MAX_FLEETS || encoded.iter().any(|f| f.len() > MAX_FLEET_BYTES) {
                return Err(());
            }
            doc.chapter_elite = Some(EliteFleets { fleets: encoded });
            Ok(Sc13112 { fleet_list: fleets })
        })?
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use shokaku_core::proto::TeamInfo;

    #[test]
    fn elite_removal_persists_all_teams_and_projects() {
        let team = TeamInfo {
            id: 1,
            ship_list: vec![1, 2, 1],
            commander_main: Some(3),
            commander_sub: None,
        };
        let mut fleets = vec![FleetInfo {
            id: 1,
            main_team: vec![team.clone()],
            submarine_team: vec![team.clone()],
            support_team: vec![team],
        }];
        remove(&mut fleets, 1);
        let state = EliteFleets {
            fleets: fleets.iter().map(Message::encode_to_vec).collect(),
        };
        let state: EliteFleets =
            serde_json::from_slice(&serde_json::to_vec(&state).unwrap()).unwrap();
        let projected = Sc13001::decode(
            project(&Sc13001::default().encode_to_vec(), &state)
                .unwrap()
                .as_slice(),
        )
        .unwrap();
        for team in projected.fleet_list[0]
            .main_team
            .iter()
            .chain(&projected.fleet_list[0].submarine_team)
            .chain(&projected.fleet_list[0].support_team)
        {
            assert_eq!(team.ship_list, vec![2]);
            assert_eq!(team.commander_main, Some(3));
        }
        assert!(serde_json::from_str::<EliteFleets>(r#"{"fleets":[[255]]}"#).is_err());
    }

    #[test]
    fn updating_one_formation_preserves_the_other_snapshot_formation() {
        let base = Sc13001 {
            fleet_list: vec![
                FleetInfo {
                    id: 3,
                    ..Default::default()
                },
                FleetInfo {
                    id: 19,
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        let replacement = FleetInfo {
            id: 0,
            main_team: vec![TeamInfo {
                id: 1,
                ship_list: vec![42],
                ..Default::default()
            }],
            ..Default::default()
        };
        let state = update(None, Some(base.clone()), 3, replacement).unwrap();
        let payload = project(&base.encode_to_vec(), &state).unwrap();
        let projected = Sc13001::decode(payload.as_slice()).unwrap();
        assert_eq!(projected.fleet_list.len(), 2);
        assert_eq!(projected.fleet_list[0], base.fleet_list[1]);
        assert_eq!(projected.fleet_list[1].id, 3);
        assert_eq!(projected.fleet_list[1].main_team[0].ship_list, vec![42]);
    }
}
