use crate::runtime::handlers::Handlers;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use shokaku::{
    gm::admin::{self, Action, Collection, Error, Filter},
    login::Region,
    network::router::{Commander, Reply},
    network::transport::GameWriter,
    proto::Sc11101,
    protocol::{Frame, encode_frame},
};
use std::{
    collections::BTreeMap,
    env,
    io::{self, BufRead, BufReader, Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    sync::{
        Arc, Mutex, Weak,
        atomic::{AtomicU32, Ordering},
        mpsc::{self, RecvTimeoutError},
    },
    thread::{self, JoinHandle},
    time::Duration,
};

const LIST_QUERY: &str = "?id=101&q=名前&offset=0&limit=20";
const COLLECTIONS: [(&str, Collection); 6] = [
    ("ships", Collection::Ships),
    ("skins", Collection::Skins),
    ("items", Collection::Items),
    ("equipment", Collection::Equipment),
    ("chapters", Collection::Chapters),
    ("events", Collection::Events),
];
const ROUTES: [(&str, &str); 6] = [
    ("GET", "/api"),
    ("GET", "/api/server"),
    ("GET", "/api/account"),
    ("GET", "/api/search"),
    ("POST", "/api/command"),
    ("POST", "/api/actions"),
];

fn index() -> Value {
    let mut endpoints: Vec<_> = ROUTES.iter().map(|(method, path)| {
        let examples = match *path {
            "/api/search" => json!([{"kind": "ships", "q": "モロトフ", "limit": 20}, {"kind": "chapters", "id": 101}]),
            "/api/command" => json!([{"text": "/ship add モロトフ"}, {"text": "/help"}, {"text": "/world reset"}]),
            "/api/actions" => json!([
                {"action": "add_resource", "target": "資金", "count": 1000},
                {"action": "add_item", "target": 20001, "count": 5},
                {"action": "add_ship", "target": "モロトフ"},
                {"action": "add_skin", "target": 702131},
                {"action": "add_equipment", "target": 34000, "count": 1},
                {"action": "max_ship", "target": "モロトフ"},
                {"action": "set_level", "level": 100},
                {"action": "clear_chapter", "target": "1-1", "through": "1-4"},
                {"action": "open_event", "target": 51601, "days": 7},
                {"action": "close_event", "target": 51601},
                {"action": "kick"},
                {"action": "reset_world"},
                {"action": "set_count", "kind": "item", "id": 20001, "count": 3},
                {"action": "set_count", "kind": "resource", "id": 1, "count": 500},
                {"action": "set_count", "kind": "equipment", "id": 34000, "count": 2},
                {"action": "delete_item", "id": 20001},
                {"action": "delete_ship", "id": 1234}
            ]),
            _ => json!([]),
        };
        json!({"method": method, "path": path, "examples": examples})
    }).collect();
    endpoints.extend(COLLECTIONS.iter().map(
        |(kind, _)| json!({"method": "GET", "path": format!("/api/{kind}"), "examples": [LIST_QUERY]}),
    ));
    let kinds: Vec<_> = COLLECTIONS.iter().map(|(name, _)| *name).collect();
    json!({"endpoints": endpoints, "search_kinds": kinds, "default_limit": 50, "max_limit": 500})
}

pub(crate) struct Client {
    peer: SocketAddr,
    writer: Arc<GameWriter>,
    account_id: AtomicU32,
}

impl Client {
    pub(crate) fn set_account(&self, account: Option<u32>) {
        self.account_id
            .store(account.unwrap_or(0), Ordering::Relaxed);
    }
}

#[derive(Default)]
pub(crate) struct Clients {
    entries: Mutex<Vec<Weak<Client>>>,
    pub(crate) order: Arc<Mutex<()>>,
}

impl Clients {
    pub(crate) fn register(&self, peer: SocketAddr, writer: Arc<GameWriter>) -> Arc<Client> {
        let client = Arc::new(Client {
            peer,
            writer,
            account_id: AtomicU32::new(0),
        });
        let mut entries = self.entries.lock().unwrap();
        entries.retain(|client| client.strong_count() > 0);
        entries.push(Arc::downgrade(&client));
        client
    }

    fn active(&self) -> Vec<Arc<Client>> {
        self.entries
            .lock()
            .unwrap()
            .iter()
            .filter_map(Weak::upgrade)
            .collect()
    }
}

pub(crate) struct Server {
    stop: mpsc::Sender<()>,
    worker: Option<JoinHandle<()>>,
}

impl Server {
    pub(crate) fn start(
        handlers: Handlers,
        account: Option<u32>,
        clients: Arc<Clients>,
    ) -> io::Result<Option<Self>> {
        let (address, is_default) = match env::var("SHOKAKU_ADMIN_API") {
            Ok(value) if value == "off" => return Ok(None),
            Ok(value) => (value, false),
            Err(env::VarError::NotPresent) => ("127.0.0.1:18081".into(), true),
            Err(error) => return Err(io::Error::new(io::ErrorKind::InvalidInput, error)),
        };
        let address: SocketAddr = address.parse().map_err(|_| {
            io::Error::new(io::ErrorKind::InvalidInput, "invalid SHOKAKU_ADMIN_API")
        })?;
        let listener = match TcpListener::bind(address) {
            Ok(listener) => listener,
            Err(error) if is_default && error.kind() == io::ErrorKind::AddrInUse => {
                eprintln!("admin API could not listen on {address}: {error}");
                return Ok(None);
            }
            Err(error) => return Err(error),
        };
        listener.set_nonblocking(true)?;
        eprintln!("admin API listening on {}", listener.local_addr()?);
        let (stop, rx) = mpsc::channel();
        let worker = thread::Builder::new()
            .name("admin-api".into())
            .spawn(move || {
                let api = Api {
                    handlers,
                    account: account.map(Commander),
                    clients,
                };
                while matches!(rx.try_recv(), Err(mpsc::TryRecvError::Empty)) {
                    match listener.accept() {
                        Ok((mut stream, _)) => {
                            let _ = api.serve(&mut stream);
                        }
                        Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                        Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                            if !matches!(
                                rx.recv_timeout(Duration::from_millis(25)),
                                Err(RecvTimeoutError::Timeout)
                            ) {
                                break;
                            }
                        }
                        Err(error) => {
                            eprintln!("admin API listener failed: {error}");
                            break;
                        }
                    }
                }
            })?;
        Ok(Some(Self {
            stop,
            worker: Some(worker),
        }))
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.stop.send(());
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

struct Api {
    handlers: Handlers,
    account: Option<Commander>,
    clients: Arc<Clients>,
}

impl Api {
    fn serve(&self, stream: &mut TcpStream) -> io::Result<()> {
        let timeout = Some(Duration::from_secs(3));
        stream.set_nonblocking(false)?;
        stream.set_read_timeout(timeout)?;
        stream.set_write_timeout(timeout)?;
        let mut allow = None;
        let response = Request::read(BufReader::new(&mut *stream)).and_then(|request| {
            allow = allowed_method(&request.path);
            self.route(&request)
        });
        let (status, body) = match response {
            Ok(body) => (200, body),
            Err(error) => (error.status, json!({"error": error.message})),
        };
        let reason = match status {
            200 => "OK",
            400 => "Bad Request",
            404 => "Not Found",
            405 => "Method Not Allowed",
            409 => "Conflict",
            403 => "Forbidden",
            413 => "Content Too Large",
            503 => "Service Unavailable",
            _ => "Internal Server Error",
        };
        let body = serde_json::to_vec(&body)?;
        write!(
            stream,
            "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n",
            body.len()
        )?;
        if status == 405
            && let Some(method) = allow
        {
            write!(stream, "Allow: {method}\r\n")?;
        }
        stream.write_all(b"\r\n")?;
        stream.write_all(&body)
    }

    fn route(&self, request: &Request) -> Result<Value, Error> {
        if request.path == "/api" && request.method == "GET" {
            return Ok(index());
        }
        if request.path == "/api/server" && request.method == "GET" {
            let region = match self.handlers.region {
                Region::Jp => "JP",
                Region::En => "EN",
                Region::Cn => "CN",
                Region::Kr => "KR",
                Region::Tw => "TW",
            };
            let clients = self.clients.active();
            let connected = clients
                .iter()
                .filter(|client| client.account_id.load(Ordering::Relaxed) != 0)
                .count();
            return Ok(json!({
                "version": env!("CARGO_PKG_VERSION"), "region": region,
                "connections": clients.len(), "connected_clients": connected
            }));
        }

        let kind = request.path.strip_prefix("/api/").and_then(collection);
        let method =
            allowed_method(&request.path).ok_or_else(|| Error::new(404, "unknown endpoint"))?;
        if request.method != method {
            return Err(Error::new(405, format!("use {method} for this endpoint")));
        }

        if request.path == "/api/search" {
            let kind = request
                .query
                .get("kind")
                .and_then(|kind| collection(kind))
                .ok_or_else(|| Error::new(400, "unknown or missing search kind"))?;
            let filter = request.filter()?;
            return self
                .handlers
                .with_context(None, |ctx| admin::search(ctx, kind, &filter));
        }

        let commander = self
            .account
            .ok_or_else(|| Error::new(503, "no account is configured"))?;
        match request.path.as_str() {
            "/api/command" => {
                #[derive(serde::Deserialize)]
                struct Command {
                    text: String,
                }
                let command: Command = request.json()?;
                self.change(commander, admin::is_kick_command(&command.text), |ctx| {
                    Ok(admin::command(ctx, commander, &command.text))
                })
            }
            "/api/actions" => {
                let action: Action = request.json()?;
                self.change(commander, matches!(action, Action::Kick), |ctx| {
                    admin::action(ctx, commander, action)
                })
            }
            "/api/account" => self
                .handlers
                .with_context(Some(commander.0), |ctx| admin::account(ctx, commander)),
            _ => self.handlers.with_context(Some(commander.0), |ctx| {
                admin::owned(
                    ctx,
                    commander,
                    kind.ok_or_else(|| Error::new(404, "unknown endpoint"))?,
                    &request.filter()?,
                )
            }),
        }
    }

    fn change(
        &self,
        commander: Commander,
        kick: bool,
        apply: impl FnOnce(&shokaku::network::router::Ctx<'_>) -> Result<Reply<Sc11101>, Error>,
    ) -> Result<Value, Error> {
        let _turn = (!kick)
            .then(|| self.clients.order.lock())
            .transpose()
            .map_err(|_| Error::new(500, "game operations poisoned"))?;
        self.handlers.with_context(Some(commander.0), |ctx| {
            self.finish(commander, apply(ctx)?, admin::gm_unavailable(ctx))
        })
    }

    fn finish(
        &self,
        commander: Commander,
        reply: Reply<Sc11101>,
        unavailable: &str,
    ) -> Result<Value, Error> {
        let message = reply.response.msg.unwrap_or_default();
        if reply.response.result != 0 {
            let status = if message == unavailable { 503 } else { 400 };
            return Err(Error::new(status, message));
        }
        let mut bytes = Vec::new();
        for push in &reply.pushes {
            bytes.extend(
                encode_frame(push.packet_id, 0, &push.payload)
                    .ok_or_else(|| Error::new(500, "game push exceeds the frame size"))?,
            );
        }
        let kick = reply.pushes.iter().any(|push| push.packet_id == 10999);
        let mut delivered = 0;
        if !bytes.is_empty() {
            for client in self.clients.active() {
                if client.account_id.load(Ordering::Relaxed) != commander.0 {
                    continue;
                }
                let sent = if kick {
                    client.set_account(None);
                    client.writer.kick(&bytes)
                } else {
                    client.writer.send(&bytes).is_ok()
                };
                if sent {
                    delivered += 1;
                    if let Some(log) = &self.handlers.frame_log {
                        for push in &reply.pushes {
                            log.record(
                                "out",
                                client.peer,
                                &Frame {
                                    marker: 0,
                                    packet_index: 0,
                                    packet_id: push.packet_id,
                                    payload: push.payload.clone(),
                                },
                            );
                        }
                    }
                }
            }
        }
        Ok(
            json!({"result": reply.response.result, "message": message, "clients_notified": delivered}),
        )
    }
}

fn allowed_method(path: &str) -> Option<&'static str> {
    ROUTES
        .iter()
        .find(|(_, candidate)| *candidate == path)
        .map(|(method, _)| *method)
        .or_else(|| {
            path.strip_prefix("/api/")
                .and_then(collection)
                .map(|_| "GET")
        })
}

fn collection(kind: &str) -> Option<Collection> {
    COLLECTIONS
        .iter()
        .find(|(name, _)| *name == kind)
        .map(|(_, collection)| *collection)
}

struct Request {
    method: String,
    path: String,
    query: BTreeMap<String, String>,
    body: Vec<u8>,
}

impl Request {
    fn read(mut reader: impl BufRead) -> Result<Self, Error> {
        let invalid = || Error::new(400, "invalid HTTP request");
        let mut line = String::new();
        let mut header = (&mut reader).take(16_384);
        header.read_line(&mut line).map_err(|_| invalid())?;
        let parts: Vec<_> = line.split_whitespace().collect();
        let [method, target, "HTTP/1.1"] = parts.as_slice() else {
            return Err(invalid());
        };
        let method = method.to_string();
        let (path, query) = target.split_once('?').unwrap_or((target, ""));
        let path = path.to_string();
        let query = query
            .split('&')
            .filter(|pair| !pair.is_empty())
            .map(|pair| {
                let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
                Ok((
                    decode_query(key).ok_or_else(invalid)?,
                    decode_query(value).ok_or_else(invalid)?,
                ))
            })
            .collect::<Result<_, Error>>()?;
        let mut length = None;
        loop {
            line.clear();
            if header.read_line(&mut line).map_err(|_| invalid())? == 0 {
                return Err(invalid());
            }
            if line == "\r\n" {
                break;
            }
            let (key, value) = line.split_once(':').ok_or_else(invalid)?;
            if key.eq_ignore_ascii_case("transfer-encoding") {
                return Err(Error::new(400, "use Content-Length"));
            }
            if key.eq_ignore_ascii_case("origin") {
                return Err(Error::new(403, "browser requests are not allowed"));
            }
            if key.eq_ignore_ascii_case("host") && !local_host(value.trim()) {
                return Err(Error::new(403, "unexpected Host header"));
            }
            if key.eq_ignore_ascii_case("content-length") {
                let value: usize = value.trim().parse().map_err(|_| invalid())?;
                if length.replace(value).is_some() {
                    return Err(invalid());
                }
            }
        }
        let length = length.unwrap_or(0);
        if length > 65_536 {
            return Err(Error::new(413, "request body is too large"));
        }
        let mut body = vec![0; length];
        reader.read_exact(&mut body).map_err(|_| invalid())?;
        Ok(Self {
            method,
            path,
            query,
            body,
        })
    }

    fn json<T: DeserializeOwned>(&self) -> Result<T, Error> {
        serde_json::from_slice(&self.body)
            .map_err(|error| Error::new(400, format!("invalid JSON: {error}")))
    }

    fn filter(&self) -> Result<Filter<'_>, Error> {
        fn number<T: std::str::FromStr>(
            query: &BTreeMap<String, String>,
            key: &str,
        ) -> Result<Option<T>, Error> {
            query
                .get(key)
                .map(|value| {
                    value
                        .parse()
                        .map_err(|_| Error::new(400, format!("invalid {key}")))
                })
                .transpose()
        }
        Ok(Filter {
            id: number(&self.query, "id")?,
            query: self.query.get("q").map_or("", String::as_str),
            offset: number(&self.query, "offset")?.unwrap_or(0),
            limit: number::<usize>(&self.query, "limit")?
                .unwrap_or(50)
                .min(500),
        })
    }
}

fn local_host(value: &str) -> bool {
    let host = match value.strip_prefix('[') {
        Some(rest) => rest.split(']').next().unwrap_or(""),
        None => value.rsplit_once(':').map_or(value, |(host, _)| host),
    };
    host.eq_ignore_ascii_case("localhost") || host.parse::<std::net::IpAddr>().is_ok()
}

fn decode_query(value: &str) -> Option<String> {
    let mut bytes = value.bytes();
    let mut decoded = Vec::new();
    while let Some(byte) = bytes.next() {
        decoded.push(match byte {
            b'+' => b' ',
            b'%' => {
                let digit = |byte: u8| (byte as char).to_digit(16).map(|digit| digit as u8);
                digit(bytes.next()?)? * 16 + digit(bytes.next()?)?
            }
            other => other,
        });
    }
    String::from_utf8(decoded).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use shokaku::{login::Lobby, network::transport::serve_many_with_pushes, protocol::read_frame};

    fn read(headers: &str) -> Result<Request, Error> {
        let text = format!("POST /api/actions HTTP/1.1\r\n{headers}\r\n");
        Request::read(BufReader::new(text.as_bytes()))
    }

    #[test]
    fn browser_and_rebinding_requests_are_rejected() {
        let host = |value: &str| read(&format!("Host: {value}\r\n"));
        assert!(host("127.0.0.1:18081").is_ok());
        assert!(host("localhost:18081").is_ok());
        assert!(host("[::1]:18081").is_ok());
        assert!(read("").is_ok());
        assert_eq!(host("evil.example:18081").err().unwrap().status, 403);
        let origin = read("Host: 127.0.0.1\r\nOrigin: https://evil.example\r\n");
        assert_eq!(origin.err().unwrap().status, 403);
    }

    fn api(address: SocketAddr, clients: Arc<Clients>) -> Api {
        Api {
            handlers: Handlers {
                region: Region::Jp,
                relay: None,
                router: Arc::default(),
                gm: true,
                grant: Arc::default(),
                gamedata: Arc::default(),
                lobby: Arc::new(Lobby::new(Region::Jp, address, None).unwrap()),
                snapshot: Arc::default(),
                created_snapshot: Arc::default(),
                level_snapshot: Arc::default(),
                gateway: Arc::default(),
                player_state: Arc::default(),
                version_check: Arc::default(),
                live_clock: false,
                observe_packets: false,
                frame_log: None,
            },
            account: Some(Commander(42)),
            clients,
        }
    }

    #[test]
    fn admin_reads_a_body_that_arrives_after_the_headers() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let address = listener.local_addr().unwrap();
        let api = api(address, Arc::default());
        let client = thread::spawn(move || {
            let mut stream = TcpStream::connect(address).unwrap();
            stream
                .write_all(b"POST /api/nothing HTTP/1.1\r\nContent-Length: 2\r\n\r\n")
                .unwrap();
            thread::sleep(Duration::from_millis(100));
            stream.write_all(b"{}").unwrap();
            let mut reply = String::new();
            stream.read_to_string(&mut reply).unwrap();
            reply
        });
        let mut stream = loop {
            match listener.accept() {
                Ok((stream, _)) => break stream,
                Err(_) => thread::sleep(Duration::from_millis(5)),
            }
        };
        api.serve(&mut stream).unwrap();
        drop(stream);
        assert!(client.join().unwrap().starts_with("HTTP/1.1 404"));
    }

    #[test]
    fn admin_push_precedes_the_game_reply_to_a_concurrent_change() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let commander = Commander(42);
        let clients = Arc::new(Clients::default());
        let game_clients = Arc::clone(&clients);
        let (stop, stopped) = mpsc::channel();
        let (connected, connection) = mpsc::channel();
        let (dispatching, dispatched) = mpsc::channel();
        let worker = thread::spawn(move || {
            let order = Some(Arc::clone(&game_clients.order));
            serve_many_with_pushes(vec![listener], stopped, order, move |peer, writer| {
                let client = game_clients.register(peer, writer);
                client.set_account(Some(commander.0));
                connected.send(()).unwrap();
                let dispatching = dispatching.clone();
                move |frame| {
                    let _client = &client;
                    dispatching.send(()).unwrap();
                    encode_frame(15005, frame.packet_index, &[])
                }
            })
            .unwrap();
        });
        let mut stream = TcpStream::connect(address).unwrap();
        let timeout = Duration::from_secs(3);
        stream.set_read_timeout(Some(timeout)).unwrap();
        connection.recv_timeout(timeout).unwrap();
        let api = api(address, clients);
        let (applying, apply_started) = mpsc::channel();
        let (release, released) = mpsc::channel();
        let admin = thread::spawn(move || {
            api.change(commander, false, |_| {
                applying.send(()).unwrap();
                released.recv_timeout(timeout).unwrap();
                Ok(Reply::from(Sc11101::default()).with_push(15001, &Sc11101::default()))
            })
            .unwrap_or_else(|error| panic!("{}", error.message))
        });
        apply_started.recv_timeout(timeout).unwrap();
        stream
            .write_all(&encode_frame(15004, 1, &[]).unwrap())
            .unwrap();
        let before_push = dispatched.recv_timeout(Duration::from_millis(100));
        release.send(()).unwrap();
        let packets = [
            read_frame(&mut stream).unwrap().unwrap().packet_id,
            read_frame(&mut stream).unwrap().unwrap().packet_id,
        ];
        let response = admin.join().unwrap();
        drop(stream);
        stop.send(()).unwrap();
        worker.join().unwrap();
        assert!(matches!(before_push, Err(RecvTimeoutError::Timeout)));
        assert_eq!(packets, [15001, 15005]);
        assert_eq!(response["clients_notified"], 1);
    }
}
