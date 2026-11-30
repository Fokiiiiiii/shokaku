use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
};
use prost::Message;

#[derive(Clone, PartialEq, Message)]
pub struct Cs10700 {
    #[prost(string, required, tag = "1")]
    pub platform: String,
    #[prost(string, required, tag = "2")]
    pub sub_platform: String,
    #[prost(uint32, required, tag = "3")]
    pub pack_index: u32,
}

impl crate::packet::Required for Cs10700 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, Message)]
pub struct LoginAddr {
    #[prost(string, required, tag = "1")]
    pub desc: String,
    #[prost(string, required, tag = "2")]
    pub ip: String,
    #[prost(uint32, required, tag = "3")]
    pub port: u32,
    #[prost(string, optional, tag = "4")]
    pub proxy_ip: Option<String>,
    #[prost(uint32, optional, tag = "5")]
    pub proxy_port: Option<u32>,
}

#[derive(Clone, PartialEq, Message)]
pub struct Sc10701 {
    #[prost(string, required, tag = "1")]
    pub url: String,
    #[prost(string, repeated, tag = "2")]
    pub version: Vec<String>,
    #[prost(message, repeated, tag = "3")]
    pub addr_list: Vec<LoginAddr>,
    #[prost(uint32, required, tag = "4")]
    pub timestamp: u32,
    #[prost(uint32, required, tag = "5")]
    pub monday_0oclock_timestamp: u32,
    #[prost(string, repeated, tag = "6")]
    pub cdn_list: Vec<String>,
}

pub struct PackageIndex;

impl Packet for PackageIndex {
    const REQUEST: u16 = 10700;
    const RESPONSE: u16 = 10701;
    type Request = Cs10700;
    type Response = Sc10701;
}

pub fn package_index(ctx: &Ctx<'_>, _req: Cs10700) -> Option<Sc10701> {
    if let Some(response) = std::env::var_os("SHOKAKU_PACKAGE_INDEX")
        .and_then(|path| std::fs::read(path).ok())
        .and_then(|bytes| configured_index(&bytes, ctx.clock.unix_seconds()))
    {
        return Some(response);
    }
    if let Some(response) = std::env::var_os("SHOKAKU_GATEWAY_SNAPSHOT")
        .and_then(|path| std::fs::read(path).ok())
        .and_then(|bytes| package_configuration(&bytes, ctx.clock.unix_seconds()))
    {
        return Some(response);
    }
    Some(Sc10701 {
        url: String::new(),
        version: Vec::new(),
        addr_list: Vec::new(),
        timestamp: ctx.clock.unix_seconds(),
        monday_0oclock_timestamp: 0,
        cdn_list: Vec::new(),
    })
}

#[derive(serde::Deserialize)]
struct PackageIndexConfig {
    url: String,
    version: Vec<String>,
    addr_list: Vec<PackageAddress>,
    monday_0oclock_timestamp: u32,
    cdn_list: Vec<String>,
}

#[derive(serde::Deserialize)]
struct PackageAddress {
    desc: String,
    ip: String,
    port: u32,
    proxy_ip: Option<String>,
    proxy_port: Option<u32>,
}

fn configured_index(bytes: &[u8], now: u32) -> Option<Sc10701> {
    let config: PackageIndexConfig = serde_json::from_slice(bytes).ok()?;
    if config
        .addr_list
        .iter()
        .any(|addr| addr.ip.is_empty() || !(1..=65535).contains(&addr.port))
    {
        return None;
    }
    let anchor = config.monday_0oclock_timestamp;
    let monday = if now >= anchor {
        anchor + (now - anchor) / 604_800 * 604_800
    } else {
        anchor.saturating_sub((anchor - now).div_ceil(604_800).saturating_mul(604_800))
    };
    Some(Sc10701 {
        url: config.url,
        version: config.version,
        addr_list: config
            .addr_list
            .into_iter()
            .map(|addr| LoginAddr {
                desc: addr.desc,
                ip: addr.ip,
                port: addr.port,
                proxy_ip: addr.proxy_ip,
                proxy_port: addr.proxy_port,
            })
            .collect(),
        timestamp: now,
        monday_0oclock_timestamp: monday,
        cdn_list: config.cdn_list,
    })
}

fn package_configuration(bytes: &[u8], now: u32) -> Option<Sc10701> {
    let config: serde_json::Value = serde_json::from_slice(bytes).ok()?;
    let packet = config.get("decoded_packet")?;
    let port = u32::try_from(packet.get("gateway_port")?.as_u64()?).ok()?;
    if !(1..=65535).contains(&port) {
        return None;
    }
    let strings = |name: &str| -> Vec<String> {
        packet
            .get(name)
            .and_then(|value| value.as_array())
            .map(|values| {
                values
                    .iter()
                    .filter_map(|value| value.as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default()
    };
    let anchor = packet.get("monday_0oclock_timestamp")?.as_u64()?;
    let anchor = u32::try_from(anchor).ok()?;
    let monday = if now >= anchor {
        anchor + (now - anchor) / 604_800 * 604_800
    } else {
        anchor.saturating_sub((anchor - now).div_ceil(604_800) * 604_800)
    };
    Some(Sc10701 {
        url: packet.get("url")?.as_str()?.to_owned(),
        version: strings("versions"),
        addr_list: vec![LoginAddr {
            desc: config.get("cohort")?.get("region")?.as_str()?.to_owned(),
            ip: packet.get("gateway_ip")?.as_str()?.to_owned(),
            port,
            proxy_ip: packet
                .get("proxy_ip")
                .and_then(|value| value.as_str())
                .map(str::to_owned),
            proxy_port: packet
                .get("proxy_port")
                .and_then(|value| value.as_u64())
                .and_then(|value| u32::try_from(value).ok()),
        }],
        timestamp: now,
        monday_0oclock_timestamp: monday,
        cdn_list: strings("cdn_list"),
    })
}

#[derive(Clone, PartialEq, Message, serde::Serialize)]
pub struct TrackInfo {
    #[prost(uint32, required, tag = "1")]
    pub track_typ: u32,
    #[prost(uint32, required, tag = "2")]
    pub track_time: u32,
    #[prost(int32, repeated, tag = "3")]
    pub int_args: Vec<i32>,
    #[prost(string, repeated, tag = "4")]
    pub str_args: Vec<String>,
}

#[derive(Clone, PartialEq, Message, serde::Serialize)]
pub struct Cs10991 {
    #[prost(message, repeated, tag = "1")]
    pub infos: Vec<TrackInfo>,
}

#[derive(Clone, PartialEq, Message)]
pub struct Empty {}

impl crate::packet::Required for Cs10991 {
    const REQUIRED: &'static [u32] = &[];
}

pub struct Tracking;

impl Packet for Tracking {
    const REQUEST: u16 = 10991;
    const RESPONSE: u16 = 10991;
    type Request = Cs10991;
    type Response = Empty;
}

pub fn tracking(ctx: &Ctx<'_>, commander: Commander, req: Option<Cs10991>) {
    if let Some(req) = req {
        record(ctx, commander, Tracking::REQUEST, &req);
    }
}

#[derive(Clone, PartialEq, Message, serde::Serialize)]
pub struct Cs10992 {
    #[prost(uint32, required, tag = "1")]
    pub track_type: u32,
    #[prost(uint32, required, tag = "2")]
    pub event_id: u32,
    #[prost(string, required, tag = "3")]
    pub para1: String,
    #[prost(string, required, tag = "4")]
    pub para2: String,
    #[prost(string, required, tag = "5")]
    pub para3: String,
}

impl crate::packet::Required for Cs10992 {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5];
}

pub struct NewTracking;

impl Packet for NewTracking {
    const REQUEST: u16 = 10992;
    const RESPONSE: u16 = 10992;
    type Request = Cs10992;
    type Response = Empty;
}

pub fn new_tracking(ctx: &Ctx<'_>, commander: Commander, req: Option<Cs10992>) {
    if let Some(req) = req {
        record(ctx, commander, NewTracking::REQUEST, &req);
    }
}

#[derive(Clone, PartialEq, Message, serde::Serialize)]
pub struct Cs10993 {
    #[prost(uint32, required, tag = "1")]
    pub action_system: u32,
    #[prost(uint32, required, tag = "2")]
    pub action_id: u32,
    #[prost(string, required, tag = "3")]
    pub action_des: String,
    #[prost(uint32, optional, tag = "4")]
    pub action_arg: Option<u32>,
}

impl crate::packet::Required for Cs10993 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

pub struct Track;

impl Packet for Track {
    const REQUEST: u16 = 10993;
    const RESPONSE: u16 = 0;
    type Request = Cs10993;
    type Response = Empty;
}

pub fn track(ctx: &Ctx<'_>, commander: Commander, req: Option<Cs10993>) {
    if let Some(req) = req {
        record(ctx, commander, Track::REQUEST, &req);
    }
}

#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
pub struct TrackingEvent {
    pub packet: u16,
    pub received_at: u32,
    pub data: serde_json::Value,
}

pub(crate) fn record(
    ctx: &Ctx<'_>,
    commander: Commander,
    packet: u16,
    data: &impl serde::Serialize,
) -> bool {
    let Some(state) = ctx.player_state else {
        return false;
    };
    let Ok(data) = serde_json::to_value(data) else {
        return false;
    };
    if data.to_string().len() > 4096 {
        return false;
    }
    let result = state.write(Some(commander.0), |doc| {
        let events = &mut doc.tracking_events;
        if events.len() >= 32 {
            events.drain(..events.len() - 31);
        }
        events.push(TrackingEvent {
            packet,
            received_at: ctx.clock.unix_seconds(),
            data,
        });
        Ok::<_, ()>(())
    });
    match result {
        Some(Ok(())) => true,
        Some(Err(crate::player::store::StoreError::Persist(error))) => {
            eprintln!("could not save tracking packet {packet}: {error}");
            false
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::{Cs10700, Cs10991, Cs10992, PackageIndex, Sc10701, package_index};
    use crate::{
        network::router::{Ctx, FixedClock},
        packet::Packet,
    };
    use prost::Message;

    #[test]
    fn package_index_returns_complete_empty_configuration() {
        let clock = FixedClock(1_800_000_000);
        let ctx = Ctx {
            player_state: None,
            grant: None,
            snapshot: None,
            gamedata: None,
            clock: &clock,
        };
        let response = package_index(
            &ctx,
            Cs10700 {
                platform: "ios".into(),
                sub_platform: "jp".into(),
                pack_index: 0,
            },
        )
        .unwrap();
        assert_eq!(PackageIndex::REQUEST, 10700);
        assert_eq!(PackageIndex::RESPONSE, 10701);
        assert_eq!(response.timestamp, 1_800_000_000);
        assert_eq!(response.monday_0oclock_timestamp, 0);
        assert!(response.url.is_empty());
        assert!(response.version.is_empty());
        assert!(response.addr_list.is_empty());
        assert!(response.cdn_list.is_empty());
        assert!(Sc10701::decode(response.encode_to_vec().as_slice()).is_ok());
    }

    #[test]
    fn package_configuration_uses_gateway_snapshot_and_live_week() {
        let config = serde_json::json!({
            "cohort": {"region": "JP"},
            "decoded_packet": {"gateway_ip": "example.test", "gateway_port": 80,
                "url": "https://example.test", "versions": ["hash"],
                "monday_0oclock_timestamp": 100, "cdn_list": ["cdn"]}
        });
        let response =
            super::package_configuration(&serde_json::to_vec(&config).unwrap(), 604_945).unwrap();
        assert_eq!(response.monday_0oclock_timestamp, 604_900);
        assert_eq!(response.addr_list[0].ip, "example.test");
        assert_eq!(response.version, ["hash"]);
        assert_eq!(response.cdn_list, ["cdn"]);
    }

    #[test]
    fn package_index_uses_configured_addresses_and_current_week() {
        let config = serde_json::json!({
            "url": "https://example.test/update", "version": ["v1", "v2"],
            "addr_list": [
                {"desc": "one", "ip": "127.0.0.1", "port": 1234},
                {"desc": "two", "ip": "gateway.test", "port": 4321,
                 "proxy_ip": "proxy.test", "proxy_port": 1000}
            ],
            "monday_0oclock_timestamp": 100, "cdn_list": ["https://cdn.test"]
        });
        let response =
            super::configured_index(&serde_json::to_vec(&config).unwrap(), 604_945).unwrap();
        assert_eq!(response.addr_list.len(), 2);
        assert_eq!(
            response.addr_list[1].proxy_ip.as_deref(),
            Some("proxy.test")
        );
        assert_eq!(response.version, ["v1", "v2"]);
        assert_eq!(response.cdn_list, ["https://cdn.test"]);
        assert_eq!(response.monday_0oclock_timestamp, 604_900);
    }

    #[test]
    fn tracking_messages_decode_client_fields() {
        let old_tracking = Cs10991 {
            infos: vec![super::TrackInfo {
                track_typ: 1,
                track_time: 100,
                int_args: vec![2, -3],
                str_args: vec!["home".into()],
            }],
        };
        assert_eq!(
            Cs10991::decode(old_tracking.encode_to_vec().as_slice()).unwrap(),
            old_tracking
        );

        let new_tracking = Cs10992 {
            track_type: 4,
            event_id: 12,
            para1: "a".into(),
            para2: "b".into(),
            para3: "c".into(),
        };
        assert_eq!(
            Cs10992::decode(new_tracking.encode_to_vec().as_slice()).unwrap(),
            new_tracking
        );
    }
}
