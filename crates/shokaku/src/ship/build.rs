use crate::{
    packet::Required,
    proto::{BuildInfo, Buildinfo, Cs12043, Cs12045, Sc12024, Sc12044, Sc12046},
    protocol::{Frame, reply},
    wire,
};
use prost::Message;

pub fn results(frame: &Frame, slots: &[Buildinfo], now: u32) -> Option<Frame> {
    if frame.marker != 0 || frame.packet_id != 12043 {
        return None;
    }
    let request = Cs12043::decode(frame.payload.as_slice()).ok()?;
    if !wire::has_fields(&frame.payload, Cs12043::REQUIRED) {
        return None;
    }
    let _ = request;
    reply(frame, 12044, &result_list(slots, now))
}

fn result_list(slots: &[Buildinfo], now: u32) -> Sc12044 {
    Sc12044 {
        info_list: slots
            .iter()
            .enumerate()
            .filter(|(_, slot)| slot.finish_time > 0 && slot.finish_time <= now)
            .map(|(index, _)| BuildInfo {
                pos: u32::try_from(index + 1).unwrap_or(u32::MAX),
                tid: crate::ship::advancement::FALLBACK_BUILD_TEMPLATE,
            })
            .collect(),
    }
}

pub struct BuildResults;

impl crate::packet::Packet for BuildResults {
    const REQUEST: u16 = 12043;
    const RESPONSE: u16 = 12044;
    type Request = Cs12043;
    type Response = Sc12044;
}

pub fn route_results(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    _request: Cs12043,
) -> Option<Sc12044> {
    let state = ctx.player_state?;
    let snapshot = ctx.snapshot?;
    let slots = state.read(Some(commander.0), |document| {
        if let Some(queue) = &document.ship_build_queue {
            return Some(Sc12044 {
                info_list: queue
                    .entries
                    .iter()
                    .enumerate()
                    .filter(|(_, entry)| entry.finish_time <= ctx.clock.unix_seconds())
                    .map(|(index, entry)| BuildInfo {
                        pos: index as u32 + 1,
                        tid: if entry.template_id == 1 {
                            crate::ship::advancement::FALLBACK_BUILD_TEMPLATE
                        } else {
                            entry.template_id
                        },
                    })
                    .collect(),
            });
        }
        let slots = match &document.collected_build_slots {
            Some(slots) => slots
                .iter()
                .map(|bytes| Buildinfo::decode(bytes.as_slice()).ok())
                .collect::<Option<Vec<_>>>(),
            None => Some(
                Sc12024::decode(snapshot.payload(12024)?)
                    .ok()?
                    .worklist_list,
            ),
        }?;
        Some(result_list(&slots, ctx.clock.unix_seconds()))
    })??;
    Some(slots)
}

pub fn confirm(frame: &Frame) -> Option<Frame> {
    if frame.marker != 0 || frame.packet_id != 12045 {
        return None;
    }
    let _ = Cs12045::decode(frame.payload.as_slice()).ok()?;
    if !wire::has_fields(&frame.payload, Cs12045::REQUIRED) {
        return None;
    }
    reply(frame, 12046, &Sc12046 { result: 0 })
}

pub struct BuildConfirm;

impl crate::packet::Packet for BuildConfirm {
    const REQUEST: u16 = 12045;
    const RESPONSE: u16 = 12046;
    type Request = Cs12045;
    type Response = Sc12046;
}

pub fn route_confirm(
    _ctx: &crate::network::router::Ctx<'_>,
    _commander: crate::network::router::Commander,
    _request: Cs12045,
) -> Option<Sc12046> {
    Some(Sc12046 { result: 0 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use prost::Message;

    #[test]
    fn build_results_list_only_finished_slots_with_matching_collect_template() {
        let request = crate::network::testkit::frame(12043, 32, &Cs12043 { r#type: 0 });
        let response = results(
            &request,
            &[
                Buildinfo {
                    time: 10,
                    finish_time: 101,
                    build_id: 1,
                },
                Buildinfo {
                    time: 10,
                    finish_time: 100,
                    build_id: 2,
                },
                Buildinfo {
                    time: 100,
                    finish_time: 0,
                    build_id: 1,
                },
            ],
            100,
        )
        .unwrap();
        assert_eq!(response.packet_id, 12044);
        assert_eq!(response.packet_index, 32);
        let decoded = Sc12044::decode(response.payload.as_slice()).unwrap();
        assert_eq!(decoded.info_list.len(), 1);
        assert_eq!(decoded.info_list[0].pos, 2);
        assert_eq!(
            decoded.info_list[0].tid,
            crate::ship::advancement::FALLBACK_BUILD_TEMPLATE
        );
    }

    #[test]
    fn build_confirmation_acknowledges_without_clearing_server_build_state() {
        let request = crate::network::testkit::frame(12045, 17, &Cs12045 { r#type: 0 });
        let response = confirm(&request).unwrap();
        assert_eq!(response.packet_id, 12046);
        assert_eq!(response.packet_index, 17);
        assert_eq!(
            Sc12046::decode(response.payload.as_slice()).unwrap().result,
            0
        );
    }
}
