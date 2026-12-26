use crate::runtime::frame_log::FrameLog;
use shokaku::{
    bootstrap::{update_check::Gateway, version_check::VersionCheckSettings},
    login::{Lobby, Region, snapshot::Snapshot},
    network::heartbeat,
    network::router::{Ctx, Router, SystemClock},
    network::session::Session,
    player::{commander_lookup, state::PlayerState},
    protocol::{Frame, encode_frame, read_frame},
};
use std::sync::{Arc, Mutex, OnceLock};

#[derive(Default)]
pub(crate) struct LevelSnapshot(Mutex<Option<(u32, Arc<Snapshot>)>>);

#[derive(Default)]
pub(crate) struct ItemUseReplay(
    Option<(u32, Frame, Vec<u8>)>,
    shokaku::guild::logistics::DonationRollover,
);

#[derive(Clone)]
pub(crate) struct Handlers {
    pub(crate) region: Region,
    pub(crate) relay: Option<shokaku::bootstrap::relay::Relay>,
    pub(crate) router: Arc<Router>,
    pub(crate) gm: bool,
    pub(crate) grant: Arc<Option<shokaku::ship::grant::GrantPlan>>,
    pub(crate) gamedata: Arc<Option<shokaku::player::gamedata::GameData>>,
    pub(crate) lobby: Arc<Lobby>,
    pub(crate) snapshot: Arc<Option<Snapshot>>,
    pub(crate) created_snapshot: Arc<OnceLock<(u32, Option<Snapshot>)>>,
    pub(crate) level_snapshot: Arc<LevelSnapshot>,
    pub(crate) gateway: Arc<Option<Gateway>>,
    pub(crate) player_state: Arc<Option<PlayerState>>,
    pub(crate) version_check: Arc<Option<VersionCheckSettings>>,
    pub(crate) live_clock: bool,
    pub(crate) observe_packets: bool,
    pub(crate) frame_log: Option<Arc<FrameLog>>,
}

impl Handlers {
    pub(crate) fn dispatch(
        &self,
        session: &mut Session,
        frame: Frame,
        item_use: &mut ItemUseReplay,
    ) -> Option<Vec<u8>> {
        if let Some(log) = &self.frame_log {
            log.record("in", session.peer, &frame);
        }
        if self.observe_packets {
            eprintln!("packet in {} {}", frame.packet_id, frame.packet_index);
        }
        let commander = session.authenticated;
        let now = shokaku::network::router::Clock::unix_seconds(&SystemClock);
        let tasks = item_use.1.observe(commander, now);
        let response = match &item_use.0 {
            Some((owner, request, bytes))
                if commander == Some(*owner)
                    && frame.packet_id == request.packet_id
                    && frame.packet_index == request.packet_index
                    && frame.payload == request.payload =>
            {
                Some(bytes.clone())
            }
            _ => self.respond(session, &frame),
        };
        if commander != session.authenticated {
            item_use.1.observe(session.authenticated, now);
        }
        if frame.packet_index != 0 {
            item_use.0 = match (frame.packet_id, commander, response.as_ref()) {
                (15002, Some(owner), Some(bytes)) => Some((owner, frame, bytes.clone())),
                _ => None,
            };
        }
        let response = if let Some(tasks) = tasks {
            use prost::Message;
            let mut bytes = encode_frame(62031, 0, &tasks.encode_to_vec())?;
            bytes.extend(response.unwrap_or_default());
            Some(bytes)
        } else {
            response
        };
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
        let snapshot = self
            .snapshot
            .as_ref()
            .as_ref()
            .or_else(|| self.created_snapshot(authenticated));
        let level_snapshot = snapshot.and_then(|snapshot| {
            let level = self
                .player_state
                .as_ref()
                .as_ref()?
                .read(authenticated, |doc| {
                    doc.commander_level(self.gamedata.as_ref().as_ref())
                })??;
            let mut cached = self
                .level_snapshot
                .0
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            if let Some((previous, projected)) = &*cached
                && *previous == level
            {
                return Some(Arc::clone(projected));
            }
            let projected = Arc::new(snapshot.with_commander_level(level)?);
            *cached = Some((level, Arc::clone(&projected)));
            Some(projected)
        });
        let snapshot = level_snapshot.as_deref().or(snapshot);
        let ctx = Ctx {
            grant: self.grant.as_ref().as_ref(),
            player_state: self.player_state.as_ref().as_ref(),
            snapshot,
            gamedata: self.gamedata.as_ref().as_ref(),
            clock: &clock,
        };
        run(&ctx)
    }

    fn created_snapshot(&self, authenticated: Option<u32>) -> Option<&Snapshot> {
        let id = authenticated?;
        let (owner, snapshot) = if let Some(cached) = self.created_snapshot.get() {
            cached
        } else {
            let state = self.player_state.as_ref().as_ref()?;
            let creation = state.read(Some(id), |doc| doc.account_creation.clone())??;
            self.created_snapshot.get_or_init(|| {
                let snapshot = match state.prepared_login_source(
                    self.region,
                    self.grant.as_ref().as_ref(),
                    self.gamedata.as_ref().as_ref(),
                ) {
                    Ok(shokaku::login::tables::Source::Saved(snapshot)) => Some(snapshot),
                    _ => None,
                }
                .map(|mut snapshot| {
                    snapshot.set_gm(self.gm);
                    snapshot
                });
                (creation.id, snapshot)
            })
        };
        if *owner == id {
            snapshot.as_ref()
        } else {
            None
        }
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
            let mut responses = self.router.dispatch_all(ctx, session, frame)?;
            if let Some(id) = session.authenticated
                && let Some(response) = responses.first()
                && let Some(push) =
                    shokaku::activity::tasks::story::after_request(ctx, id, frame, response)
            {
                responses.push(Frame {
                    marker: 0,
                    packet_id: push.packet_id,
                    packet_index: 0,
                    payload: push.payload,
                });
            }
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
                let response = self.player_state.as_ref().as_ref()?.respond_with_snapshot(
                    frame,
                    session.authenticated,
                    snapshot,
                )?;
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
                        return shokaku::login::projection::sync(
                            snapshot,
                            id,
                            frame,
                            &Default::default(),
                            shokaku::network::router::Clock::unix_seconds(ctx.clock),
                            Some(grant),
                            &shokaku::player::rename::RenameRules::from_gamedata(
                                self.gamedata.as_ref().as_ref(),
                            ),
                            self.gamedata.as_ref().as_ref(),
                        );
                    }
                    return snapshot.respond(id, frame);
                };
                let now = shokaku::network::router::Clock::unix_seconds(ctx.clock);
                shokaku::shop::charge::deliver_month_rewards(ctx, id);
                let _ = shokaku::operations::commission_run::refresh_for_login(ctx, id);
                let _ = shokaku::backyard::pop::seed_for_login(ctx, id);
                let _ = shokaku::ship::rows::repair_for_login(ctx, id);
                let _ = shokaku::ship::morale::recover_for_login(ctx, id);
                let _ = shokaku::activity::tasks::story::refresh_for_login(ctx, id);
                state
                    .read(Some(id), |doc| {
                        shokaku::login::projection::sync(
                            snapshot,
                            id,
                            frame,
                            doc,
                            now,
                            self.grant.as_ref().as_ref(),
                            &shokaku::player::rename::RenameRules::from_gamedata(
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
                    .and_then(|id| shokaku::shop::charge::deliver_month_rewards(ctx, id))
                {
                    use prost::Message;
                    bytes.extend(encode_frame(30001, 0, &counts.encode_to_vec())?);
                }
                Some(bytes)
            }
            10_026 => commander_lookup::handle(frame, |id| {
                let mut profile = self
                    .snapshot
                    .as_ref()
                    .as_ref()
                    .or_else(|| self.created_snapshot(Some(id)))?
                    .authenticated_profile(id)?;
                if let Some(level) = ctx
                    .player_state
                    .and_then(|state| state.read(Some(id), |doc| doc.commander_level(ctx.gamedata)))
                    .flatten()
                {
                    profile.level = level;
                }
                Some(profile)
            })
            .and_then(|response| {
                encode_frame(response.packet_id, response.packet_index, &response.payload)
            }),
            _ => self
                .lobby
                .dispatch(session.peer, frame, &mut session.authenticated)
                .or_else(|| heartbeat::dispatch(frame)),
        }
    }
}

pub(crate) fn schedule_auction_push(
    bytes: &mut Vec<u8>,
    writer: &Arc<shokaku::network::transport::GameWriter>,
    generation: &Arc<std::sync::atomic::AtomicUsize>,
) {
    use std::{sync::atomic::Ordering, time::Duration};
    let mut input = bytes.as_slice();
    while !input.is_empty() {
        let offset = bytes.len() - input.len();
        let Ok(Some(frame)) = read_frame(&mut input) else {
            return;
        };
        if matches!(frame.packet_id, 23400 | 23412) {
            generation.fetch_add(1, Ordering::Relaxed);
        }
        if matches!(frame.packet_id, 23401 | 23408) {
            let next = bytes.split_off(offset);
            let writer = Arc::downgrade(writer);
            let generation = Arc::clone(generation);
            let this = generation.load(Ordering::Relaxed);
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_secs(u64::from(
                    shokaku::minigame::auctiongame_packets::ROUND_RESULT_SECONDS,
                )));
                if generation.load(Ordering::Relaxed) == this
                    && let Some(writer) = writer.upgrade()
                {
                    let _ = writer.send(&next);
                }
            });
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shokaku::{
        login::account_creation::AccountCreation,
        player::{
            commander_lookup::AuthenticatedProfile,
            document::PlayerDocument,
            store::{self, StoreError},
        },
    };

    #[test]
    fn created_snapshot_is_shared_after_account_creation() {
        let path =
            std::env::temp_dir().join(format!("shokaku-created-cache-{}.json", std::process::id()));
        let id = 42;
        store::initialize(
            &path,
            &PlayerDocument {
                region: "JP".into(),
                account_id: id,
                commander_id: id,
                ..Default::default()
            },
        )
        .unwrap();
        let state = PlayerState::load(
            &path,
            Region::Jp,
            AuthenticatedProfile {
                account_id: id,
                commander_id: id,
                level: 1,
            },
            &Default::default(),
        )
        .unwrap();
        let peer = "127.0.0.1:0".parse().unwrap();
        let handlers = Handlers {
            region: Region::Jp,
            relay: None,
            router: Arc::default(),
            gm: false,
            grant: Arc::default(),
            gamedata: Arc::default(),
            lobby: Arc::new(Lobby::new(Region::Jp, peer, None).unwrap()),
            snapshot: Arc::default(),
            created_snapshot: Arc::default(),
            level_snapshot: Arc::default(),
            gateway: Arc::default(),
            player_state: Arc::new(Some(state)),
            version_check: Arc::default(),
            live_clock: false,
            observe_packets: false,
            frame_log: None,
        };
        handlers.with_context(Some(id), |ctx| assert!(ctx.snapshot.is_none()));
        let state = handlers.player_state.as_ref().as_ref().unwrap();
        let check_save = |result| match result {
            Some(Ok(())) => {}
            Some(Err(StoreError::Persist(error))) => panic!("could not save test state: {error}"),
            Some(Err(StoreError::Rejected(()))) => panic!("test state update was rejected"),
            None => panic!("test state is unavailable for account {id}"),
        };
        check_save(state.write(Some(id), |doc| {
            doc.account_creation = Some(AccountCreation {
                id,
                name: "Player".into(),
                ship_id: shokaku::login::new_account::starter_ships(Region::Jp)[0],
                created_at: 1_700_000_000,
            });
            Ok(())
        }));
        let clone = handlers.clone();
        handlers.with_context(Some(id), |first| {
            clone.with_context(Some(id), |next| {
                assert!(std::ptr::eq(
                    first.snapshot.unwrap(),
                    next.snapshot.unwrap()
                ));
            });
        });
        handlers.with_context(None, |ctx| assert!(ctx.snapshot.is_none()));
        handlers.with_context(Some(id + 1), |ctx| assert!(ctx.snapshot.is_none()));
        let set_level = |level| {
            check_save(state.write(Some(id), |doc| {
                doc.gm.get_or_insert_with(Default::default).commander_level = Some(level);
                Ok(())
            }));
        };
        let level = |snapshot: &Snapshot| snapshot.authenticated_profile(id).unwrap().level;
        set_level(25);
        handlers.with_context(Some(id), |ctx| {
            let first = ctx.snapshot.unwrap();
            assert_eq!(level(first), 25);
            clone.with_context(Some(id), |ctx| {
                assert!(std::ptr::eq(first, ctx.snapshot.unwrap()));
            });
            set_level(26);
            clone.with_context(Some(id), |ctx| {
                assert_eq!(level(ctx.snapshot.unwrap()), 26);
            });
            assert_eq!(level(first), 25);
        });
        drop((clone, handlers));
        std::fs::remove_file(shokaku::player::database::path(&path)).unwrap();
        std::fs::remove_file(path.with_extension("redb.lock")).unwrap();
    }
}
