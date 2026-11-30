#![forbid(unsafe_code)]

mod runtime;
mod startup;

use runtime::handlers::{Handlers, ItemUseReplay};
use shokaku::{network::session::Session, network::transport::serve_many_with_pushes};
use std::error::Error;
use std::sync::Arc;

fn main() -> Result<(), Box<dyn Error>> {
    let (addresses, region) = startup::arguments()?;
    serve(startup::prepare(&addresses, region)?)
}

fn serve(server: startup::Server) -> Result<(), Box<dyn Error>> {
    let startup::Server {
        listeners,
        stop_rx,
        handlers,
        account_id,
    } = server;
    let clients = Arc::new(runtime::admin_http::Clients::default());
    let admin =
        runtime::admin_http::Server::start(handlers.clone(), account_id, Arc::clone(&clients))?;
    let admin_enabled = admin.is_some();
    let order = admin_enabled.then(|| Arc::clone(&clients.order));
    serve_many_with_pushes(listeners, stop_rx, order, move |peer, writer| {
        let handlers = handlers.clone();
        let mut disconnect = MeowfficerDisconnectGuard {
            handlers: handlers.clone(),
            account_id: 0,
            opened: false,
        };
        let client = admin_enabled.then(|| clients.register(peer, Arc::clone(&writer)));
        let auction_generation = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let mut session = Session::new(peer);
        let mut item_use = ItemUseReplay::default();
        move |frame| {
            let packet = frame.packet_id;
            let scene_open = (packet == 25036)
                .then(|| {
                    <shokaku::proto::Cs25036 as prost::Message>::decode(frame.payload.as_slice())
                        .ok()
                })
                .flatten()
                .filter(|request| request.is_open <= 1)
                .map(|request| request.is_open == 0);
            let mut reply = handlers.dispatch(&mut session, frame, &mut item_use);
            disconnect.record(
                session.authenticated.unwrap_or(0),
                session.authenticated.and(scene_open),
            );
            if matches!(packet, 23405 | 23409 | 23418)
                && let Some(bytes) = &mut reply
            {
                runtime::handlers::schedule_auction_push(bytes, &writer, &auction_generation);
            }
            if let Some(client) = &client {
                client.set_account(session.authenticated);
            }
            reply
        }
    })?;
    Ok(())
}

struct MeowfficerDisconnectGuard {
    handlers: Handlers,
    account_id: u32,
    opened: bool,
}

impl MeowfficerDisconnectGuard {
    fn record(&mut self, account_id: u32, scene_open: Option<bool>) {
        self.account_id = account_id;
        if let Some(scene_open) = scene_open {
            self.opened = scene_open;
        }
    }
}

impl Drop for MeowfficerDisconnectGuard {
    fn drop(&mut self) {
        if self.account_id == 0 || !self.opened {
            return;
        }
        if let Some(state) = self.handlers.player_state.as_ref().as_ref() {
            let now = shokaku::network::router::Clock::unix_seconds(
                &shokaku::network::router::SystemClock,
            );
            shokaku::meowfficer::home::disconnect_scene(
                state,
                self.account_id,
                self.handlers.gamedata.as_ref().as_ref(),
                now,
            );
        }
    }
}
