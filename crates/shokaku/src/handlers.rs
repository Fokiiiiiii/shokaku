use crate::frame_log::FrameLog;
use shokaku::{
    bootstrap::{update_check::Gateway, version_check::VersionCheckSettings},
    heartbeat,
    login::{
        Lobby, Region,
        new_account::{self, NewAccount},
        snapshot::Snapshot,
    },
    player::{commander_lookup, state::PlayerState},
    protocol::{Frame, encode_frame, read_frame},
    router::{Ctx, Router, SystemClock},
    session::Session,
};
use std::sync::Arc;

#[derive(Clone)]
pub(crate) struct Handlers {
    pub(crate) region: Region,
    pub(crate) relay: Option<shokaku::bootstrap::relay::Relay>,
    pub(crate) router: Arc<Router>,
    pub(crate) gm: bool,
    pub(crate) grant: Arc<Option<shokaku::ship_grant::GrantPlan>>,
    pub(crate) gamedata: Arc<Option<shokaku::gamedata::GameData>>,
    pub(crate) lobby: Arc<Lobby>,
    pub(crate) snapshot: Arc<Option<Snapshot>>,
    pub(crate) gateway: Arc<Option<Gateway>>,
    pub(crate) player_state: Arc<Option<PlayerState>>,
    pub(crate) version_check: Arc<Option<VersionCheckSettings>>,
    pub(crate) live_clock: bool,
    pub(crate) observe_packets: bool,
    pub(crate) frame_log: Option<Arc<FrameLog>>,
}

impl Handlers {
    pub(crate) fn dispatch(&self, session: &mut Session, frame: Frame) -> Option<Vec<u8>> {
        if let Some(log) = &self.frame_log {
            log.record("in", session.peer, &frame);
        }
        if self.observe_packets {
            eprintln!("packet in {} {}", frame.packet_id, frame.packet_index);
        }
        let response = self.respond(session, &frame);
        if (self.observe_packets || self.frame_log.is_some())
            && let Some(bytes) = response.as_ref()
        {
            let mut input = bytes.as_slice();
            while let Ok(Some(packet)) = read_frame(&mut input) {
                if let Some(log) = &self.frame_log {
                    log.record("out", session.peer, &packet);
                }
                if self.observe_packets {
                    eprintln!("packet out {} {}", packet.packet_id, packet.packet_index);
                }
            }
        }
        response
    }

    pub(crate) fn with_context<R>(
        &self,
        authenticated: Option<u32>,
        run: impl FnOnce(&Ctx<'_>) -> R,
    ) -> R {
        let clock = SystemClock;
        let mut created_snapshot = if self.snapshot.is_none() {
            self.player_state.as_ref().as_ref().and_then(|state| {
                state
                    .read(authenticated, |doc| {
                        let creation = doc.account_creation.as_ref()?;
                        let account = NewAccount {
                            name: creation.name.clone(),
                            ship_id: creation.ship_id,
                            account_id: creation.id,
                            now: creation.created_at,
                        };
                        match self.gamedata.as_ref().as_ref() {
                            Some(data) => new_account::generate_created(account, data, self.region),
                            None => {
                                new_account::generate_created_without_data(account, self.region)
                            }
                        }
                    })
                    .flatten()
            })
        } else {
            None
        };
        if let Some(snapshot) = &mut created_snapshot {
            snapshot.set_gm(self.gm);
        }
        let snapshot = self
            .snapshot
            .as_ref()
            .as_ref()
            .or(created_snapshot.as_ref());
        let level_snapshot = snapshot.and_then(|snapshot| {
            let level = self
                .player_state
                .as_ref()
                .as_ref()?
                .read(authenticated, |doc| doc.gm.as_ref()?.commander_level)??;
            snapshot.with_commander_level(level)
        });
        let snapshot = level_snapshot.as_ref().or(snapshot);
        let ctx = Ctx {
            grant: self.grant.as_ref().as_ref(),
            player_state: self.player_state.as_ref().as_ref(),
            snapshot,
            gamedata: self.gamedata.as_ref().as_ref(),
            clock: &clock,
        };
        run(&ctx)
    }

    fn respond(&self, session: &mut Session, frame: &Frame) -> Option<Vec<u8>> {
        self.with_context(session.authenticated, |ctx| {
            self.respond_with_context(session, frame, ctx)
        })
    }

    fn respond_with_context(
        &self,
        session: &mut Session,
        frame: &Frame,
        ctx: &Ctx<'_>,
    ) -> Option<Vec<u8>> {
        let snapshot = ctx.snapshot;
        if self.router.has_handler(frame.packet_id) {
            let responses = self.router.dispatch_all(ctx, session, frame)?;
            if responses.iter().any(|response| response.packet_id == 10999) {
                session.authenticated = None;
            }
            return responses
                .into_iter()
                .try_fold(Vec::new(), |mut bytes, response| {
                    bytes.extend(encode_frame(
                        response.packet_id,
                        response.packet_index,
                        &response.payload,
                    )?);
                    Some(bytes)
                });
        }
        if matches!(frame.packet_id, 10_800 | 10_996)
            && let Some(relay) = &self.relay
        {
            return relay.forward_or_fallback(frame, || match frame.packet_id {
                10_996 => {
                    let response = self.version_check.as_ref().as_ref()?.respond(frame)?;
                    encode_frame(response.packet_id, response.packet_index, &response.payload)
                }
                10_800 => self
                    .gateway
                    .as_ref()
                    .as_ref()?
                    .respond_with_clock(frame, self.live_clock),
                _ => None,
            });
        }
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
            18_001 | 18_006 | 18_104 | 60_037 => {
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
                .respond_fleet_with_created_snapshot(
                    frame,
                    session.authenticated,
                    snapshot,
                    self.grant.as_ref().as_ref(),
                ),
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
                let snapshot = snapshot?;
                let Some(state) = self.player_state.as_ref().as_ref() else {
                    if let Some(grant) = self.grant.as_ref().as_ref() {
                        return shokaku::login::projection::project_with_data(
                            snapshot,
                            id,
                            frame,
                            &Default::default(),
                            shokaku::router::Clock::unix_seconds(ctx.clock),
                            Some(grant),
                            &shokaku::player_rename::RenameRules::from_gamedata(
                                self.gamedata.as_ref().as_ref(),
                            ),
                            self.gamedata.as_ref().as_ref(),
                        );
                    }
                    return snapshot.respond(id, frame);
                };
                let now = shokaku::router::Clock::unix_seconds(ctx.clock);
                shokaku::charge_packets::deliver_month_rewards(ctx, id);
                state
                    .read(Some(id), |doc| {
                        shokaku::login::projection::project_with_data(
                            snapshot,
                            id,
                            frame,
                            doc,
                            now,
                            self.grant.as_ref().as_ref(),
                            &shokaku::player_rename::RenameRules::from_gamedata(
                                self.gamedata.as_ref().as_ref(),
                            ),
                            self.gamedata.as_ref().as_ref(),
                        )
                    })
                    .flatten()
            }
            10_100 => {
                let mut bytes = heartbeat::dispatch(frame)?;
                if let Some(counts) = session
                    .authenticated
                    .and_then(|id| shokaku::charge_packets::deliver_month_rewards(ctx, id))
                {
                    use prost::Message;
                    bytes.extend(encode_frame(30001, 0, &counts.encode_to_vec())?);
                }
                Some(bytes)
            }
            10_026 => {
                let profile = session
                    .authenticated
                    .as_ref()
                    .and_then(|id| snapshot?.authenticated_profile(*id));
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
