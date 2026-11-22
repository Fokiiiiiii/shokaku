use crate::login::Region;
use crate::protocol::{Frame, encode_frame};
use prost::Message;
use serde::Deserialize;
use std::{
    fs::File,
    io::{self, Read},
    path::Path,
};

#[derive(Deserialize)]
struct Config {
    cohort: Cohort,
    request: RequestConfig,
    decoded_packet: PacketConfig,
    response_versions: Vec<String>,
}
#[derive(Deserialize)]
struct Cohort {
    region: String,
}
#[derive(Deserialize)]
struct RequestConfig {
    packet_id: u16,
    state: u32,
    platform: String,
}
#[derive(Deserialize)]
struct PacketConfig {
    gateway_ip: String,
    gateway_port: u32,
    url: String,
    versions: Vec<String>,
    proxy_ip: Option<String>,
    proxy_port: Option<u32>,
    is_ts: u32,
    timestamp: u32,
    monday_0oclock_timestamp: u32,
    #[serde(default)]
    cdn_list: Vec<String>,
}
#[derive(Clone, PartialEq, Message)]
struct Request {
    #[prost(uint32, optional, tag = "1")]
    state: Option<u32>,
    #[prost(string, optional, tag = "2")]
    platform: Option<String>,
}
#[derive(Clone, PartialEq, Message)]
struct Response {
    #[prost(string, required, tag = "1")]
    gateway_ip: String,
    #[prost(uint32, required, tag = "2")]
    gateway_port: u32,
    #[prost(string, required, tag = "3")]
    url: String,
    #[prost(string, repeated, tag = "4")]
    version: Vec<String>,
    #[prost(string, optional, tag = "5")]
    proxy_ip: Option<String>,
    #[prost(uint32, optional, tag = "6")]
    proxy_port: Option<u32>,
    #[prost(uint32, required, tag = "7")]
    is_ts: u32,
    #[prost(uint32, required, tag = "8")]
    timestamp: u32,
    #[prost(uint32, required, tag = "9")]
    monday_0oclock_timestamp: u32,
    #[prost(string, repeated, tag = "10")]
    cdn_list: Vec<String>,
}
pub struct Gateway {
    state: u32,
    platform: String,
    response: Response,
}
impl Gateway {
    pub fn load(path: impl AsRef<Path>, region: Region) -> io::Result<Self> {
        const MAX_SIZE: u64 = 1024 * 1024;
        let mut bytes = Vec::new();
        File::open(path)?
            .take(MAX_SIZE + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_SIZE {
            return Err(invalid("gateway configuration too large"));
        }
        Self::from_json(&bytes, region)
    }
    fn from_json(bytes: &[u8], region: Region) -> io::Result<Self> {
        let config: Config = serde_json::from_slice(bytes).map_err(invalid)?;
        let region_matches = Region::parse(&config.cohort.region)
            .is_some_and(|r| std::mem::discriminant(&r) == std::mem::discriminant(&region));
        let p = config.decoded_packet;
        if !region_matches
            || config.request.packet_id != 10800
            || config.request.platform.is_empty()
            || p.gateway_ip.trim().is_empty()
            || p.gateway_port == 0
            || p.gateway_port > 65535
            || (!p.url.is_empty() && !crate::bootstrap::version_check::valid_store_url(&p.url))
            || p.versions.is_empty()
            || p.versions != config.response_versions
            || p.versions.iter().any(|v| v.trim().is_empty())
            || p.timestamp == 0
            || p.monday_0oclock_timestamp == 0
            || p.proxy_port.is_some_and(|port| port > 65535)
            || p.cdn_list.iter().any(|s| s.trim().is_empty())
        {
            return Err(invalid("invalid gateway configuration"));
        }
        let response = Response {
            gateway_ip: p.gateway_ip,
            gateway_port: p.gateway_port,
            url: p.url,
            version: p.versions,
            proxy_ip: p.proxy_ip,
            proxy_port: p.proxy_port,
            is_ts: p.is_ts,
            timestamp: p.timestamp,
            monday_0oclock_timestamp: p.monday_0oclock_timestamp,
            cdn_list: p.cdn_list,
        };
        if response.encoded_len() > usize::from(u16::MAX) - 5 {
            return Err(invalid("gateway response too large"));
        }
        Ok(Self {
            state: config.request.state,
            platform: config.request.platform,
            response,
        })
    }
    pub fn respond(&self, frame: &Frame) -> Option<Vec<u8>> {
        self.respond_with_clock(frame, false)
    }
    pub fn respond_with_clock(&self, frame: &Frame, live_clock: bool) -> Option<Vec<u8>> {
        if frame.packet_id != 10800 || frame.marker != 0 {
            return None;
        }
        let request = Request::decode(frame.payload.as_slice()).ok()?;
        if request.state != Some(self.state) || request.platform.as_deref() != Some(&self.platform)
        {
            return None;
        }
        let mut response = self.response.clone();
        if live_clock {
            response.timestamp = u32::try_from(
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .ok()?
                    .as_secs(),
            )
            .ok()?;
        }
        encode_frame(10801, frame.packet_index, &response.encode_to_vec())
    }
}
fn invalid(error: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::read_frame;
    use serde_json::{Value, json};

    fn fixture() -> Value {
        json!({
            "cohort": {"region":"JP"},
            "request": {"packet_id":10800, "state":70, "platform":"0"},
            "decoded_packet": {
                "gateway_ip":"gateway.example.test", "gateway_port":80,
                "url":"https://example.test/store",
                "versions":["$azhash$fixture", "dTag-1"],
                "is_ts":0, "timestamp":1785934230, "monday_0oclock_timestamp":1606057200
            },
            "response_versions":["$azhash$fixture", "dTag-1"]
        })
    }
    fn load(value: &Value, region: Region) -> io::Result<Gateway> {
        Gateway::from_json(&serde_json::to_vec(value).unwrap(), region)
    }
    fn request(index: u16) -> Frame {
        Frame {
            marker: 0,
            packet_id: 10800,
            packet_index: index,
            payload: Request {
                state: Some(70),
                platform: Some("0".into()),
            }
            .encode_to_vec(),
        }
    }
    #[test]
    fn response_has_expected_fields_and_header() {
        let gateway = load(&fixture(), Region::Jp).unwrap();
        for index in [0, 1, 65535] {
            let bytes = gateway.respond(&request(index)).unwrap();
            let frame = read_frame(&mut bytes.as_slice()).unwrap().unwrap();
            assert_eq!(
                (frame.marker, frame.packet_id, frame.packet_index),
                (0, 10801, index)
            );
            let p = Response::decode(frame.payload.as_slice()).unwrap();
            assert_eq!(p.gateway_ip, "gateway.example.test");
            assert_eq!(p.gateway_port, 80);
            assert_eq!(p.url, "https://example.test/store");
            assert_eq!(p.version, ["$azhash$fixture", "dTag-1"]);
            assert_eq!(
                (p.is_ts, p.timestamp, p.monday_0oclock_timestamp),
                (0, 1785934230, 1606057200)
            );
            assert_eq!(p.proxy_ip, None);
        }
    }
    #[test]
    fn live_clock_changes_only_timestamp_and_preserves_sequence() {
        let mut value = fixture();
        value["decoded_packet"]["proxy_ip"] = json!("");
        value["decoded_packet"]["proxy_port"] = json!(0);
        let gateway = load(&value, Region::Jp).unwrap();
        let before = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let bytes = gateway.respond_with_clock(&request(321), true).unwrap();
        let after = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let frame = read_frame(&mut bytes.as_slice()).unwrap().unwrap();
        assert_eq!((frame.packet_id, frame.packet_index), (10801, 321));
        let mut response = Response::decode(frame.payload.as_slice()).unwrap();
        assert!((before..=after).contains(&u64::from(response.timestamp)));
        response.timestamp = gateway.response.timestamp;
        assert_eq!(response, gateway.response);
    }
    #[test]
    fn preserves_explicit_empty_proxy_fields() {
        let mut value = fixture();
        value["decoded_packet"]["proxy_ip"] = json!("");
        value["decoded_packet"]["proxy_port"] = json!(0);
        let gateway = load(&value, Region::Jp).unwrap();
        let bytes = gateway.respond(&request(0)).unwrap();
        let frame = read_frame(&mut bytes.as_slice()).unwrap().unwrap();
        let response = Response::decode(frame.payload.as_slice()).unwrap();
        assert_eq!(response.proxy_ip.as_deref(), Some(""));
        assert_eq!(response.proxy_port, Some(0));
    }
    #[test]
    fn accepts_explicit_empty_url_and_independent_proxy_fields() {
        for url in ["", "http://example.test/path", "https://example.test/path"] {
            let mut value = fixture();
            value["decoded_packet"]["url"] = json!(url);
            value["decoded_packet"]["proxy_ip"] = json!("");
            let gateway = load(&value, Region::Jp).unwrap();
            let bytes = gateway.respond(&request(0)).unwrap();
            let frame = read_frame(&mut bytes.as_slice()).unwrap().unwrap();
            let response = Response::decode(frame.payload.as_slice()).unwrap();
            assert_eq!(response.url, url);
            assert_eq!(response.proxy_ip.as_deref(), Some(""));
            assert_eq!(response.proxy_port, None);
            value["decoded_packet"]
                .as_object_mut()
                .unwrap()
                .remove("proxy_ip");
            value["decoded_packet"]["proxy_port"] = json!(0);
            let gateway = load(&value, Region::Jp).unwrap();
            let bytes = gateway.respond(&request(0)).unwrap();
            let frame = read_frame(&mut bytes.as_slice()).unwrap().unwrap();
            let response = Response::decode(frame.payload.as_slice()).unwrap();
            assert_eq!(response.proxy_ip, None);
            assert_eq!(response.proxy_port, Some(0));
        }
    }
    #[test]
    fn rejects_wrong_or_malformed_requests() {
        let gateway = load(&fixture(), Region::Jp).unwrap();
        let mut frame = request(0);
        frame.marker = 1;
        assert!(gateway.respond(&frame).is_none());
        frame.marker = 0;
        frame.packet_id = 10802;
        assert!(gateway.respond(&frame).is_none());
        frame.packet_id = 10800;
        for payload in [vec![], vec![8, 70], vec![8, 70, 18, 1, b'1'], vec![0xff]] {
            frame.payload = payload;
            assert!(gateway.respond(&frame).is_none());
        }
    }
    #[test]
    fn rejects_oversized_file() {
        let path =
            std::env::temp_dir().join(format!("shokaku-gateway-{}.json", std::process::id()));
        std::fs::write(&path, vec![b' '; 1024 * 1024 + 1]).unwrap();
        let result = Gateway::load(&path, Region::Jp);
        std::fs::remove_file(path).unwrap();
        assert_eq!(result.err().unwrap().kind(), io::ErrorKind::InvalidData);
    }
    #[test]
    fn rejects_invalid_or_mismatched_configuration() {
        let value = fixture();
        assert!(load(&value, Region::En).is_err());
        for (section, key, bad) in [
            ("cohort", "region", json!("XX")),
            ("request", "state", Value::Null),
            ("request", "platform", json!("")),
            ("request", "packet_id", json!(1)),
            ("decoded_packet", "gateway_port", json!(0)),
            ("decoded_packet", "url", json!("ftp://example.test")),
            ("decoded_packet", "versions", json!([])),
        ] {
            let mut modified = value.clone();
            modified[section][key] = bad;
            assert!(load(&modified, Region::Jp).is_err(), "{section}.{key}");
        }
        assert!(Gateway::from_json(b"{", Region::Jp).is_err());
        assert!(Gateway::load("/nonexistent/shokaku-gateway.json", Region::Jp).is_err());
    }
}
