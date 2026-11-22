use crate::session::Session;
use shokaku::{
    bootstrap::{update_check::Gateway, version_check::VersionCheckSettings},
    heartbeat,
    login::{Lobby, snapshot::Snapshot},
    player::{commander_lookup, state::PlayerState},
    protocol::{Frame, encode_frame, read_frame},
};
use std::sync::Arc;

#[derive(Clone)]
pub(crate) struct Handlers {
    pub(crate) lobby: Arc<Lobby>,
    pub(crate) snapshot: Arc<Option<Snapshot>>,
    pub(crate) gateway: Arc<Option<Gateway>>,
    pub(crate) player_state: Arc<Option<PlayerState>>,
    pub(crate) version_check: Arc<Option<VersionCheckSettings>>,
    pub(crate) live_clock: bool,
    pub(crate) observe_packets: bool,
}

impl Handlers {
    pub(crate) fn dispatch(&self, session: &mut Session, frame: Frame) -> Option<Vec<u8>> {
        if self.observe_packets {
            eprintln!("packet in {} {}", frame.packet_id, frame.packet_index);
        }
        let response = self.respond(session, &frame);
        if self.observe_packets
            && let Some(bytes) = response.as_ref()
        {
            let mut input = bytes.as_slice();
            while let Ok(Some(packet)) = read_frame(&mut input) {
                eprintln!("packet out {} {}", packet.packet_id, packet.packet_index);
            }
        }
        response
    }

    fn respond(&self, session: &mut Session, frame: &Frame) -> Option<Vec<u8>> {
        match frame.packet_id {
            18_003 => self
                .player_state
                .as_ref()
                .as_ref()?
                .replace_rivals(frame, session.authenticated)
                .and_then(|frames| {
                    frames
                        .into_iter()
                        .try_fold(Vec::new(), |mut encoded, frame| {
                            encoded.extend(encode_frame(
                                frame.packet_id,
                                frame.packet_index,
                                &frame.payload,
                            )?);
                            Some(encoded)
                        })
                }),
            18_001 | 18_008 | 18_006 | 18_104 | 12_022 | 60_037 => {
                let response = self
                    .player_state
                    .as_ref()
                    .as_ref()?
                    .respond(frame, session.authenticated)?;
                encode_frame(response.packet_id, response.packet_index, &response.payload)
            }
            12102 | 12104 => self
                .player_state
                .as_ref()
                .as_ref()?
                .respond_fleet(frame, session.authenticated),
            10_996 => {
                let response = self.version_check.as_ref().as_ref()?.respond(frame)?;
                encode_frame(response.packet_id, response.packet_index, &response.payload)
            }
            10_800 => self
                .gateway
                .as_ref()
                .as_ref()?
                .respond_with_clock(frame, self.live_clock),
            11_001 => {
                let id = session.authenticated?;
                let snapshot = self.snapshot.as_ref().as_ref()?;
                let Some(state) = self.player_state.as_ref().as_ref() else {
                    return snapshot.respond(id, frame);
                };
                let locks = state.ship_locks(Some(id)).unwrap_or_default();
                let groups = state.fleet_groups(Some(id));
                snapshot.respond_with_fleet_state(id, frame, &locks, groups.as_deref())
            }
            10_026 => {
                let profile = session
                    .authenticated
                    .as_ref()
                    .and_then(|id| self.snapshot.as_ref().as_ref()?.authenticated_profile(*id));
                commander_lookup::handle(frame, profile).and_then(|response| {
                    encode_frame(response.packet_id, response.packet_index, &response.payload)
                })
            }
            _ => self
                .lobby
                .dispatch(session.peer, frame, &mut session.authenticated)
                .or_else(|| heartbeat::dispatch(frame)),
        }
    }
}
