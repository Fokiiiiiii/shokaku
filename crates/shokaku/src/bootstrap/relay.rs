use crate::protocol::{Frame, encode_frame, read_frame};
use prost::Message;
use shokaku_core::{
    packet::Required,
    proto::{Sc10801, Sc10997},
    wire::{WireMessage, WireValue},
};
use std::{
    io::{self, Write},
    net::{SocketAddr, TcpStream, ToSocketAddrs},
    time::Duration,
};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const READ_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Clone)]
pub struct Relay {
    pub upstream: String,
    pub advertise: SocketAddr,
    connect_timeout: Duration,
    read_timeout: Duration,
}

#[derive(Message)]
struct Request {
    #[prost(uint32, optional, tag = "1")]
    state: Option<u32>,
    #[prost(string, optional, tag = "2")]
    platform: Option<String>,
}

impl Relay {
    pub fn new(upstream: String, advertise: SocketAddr) -> Self {
        Self::with_timeouts(upstream, advertise, CONNECT_TIMEOUT, READ_TIMEOUT)
    }

    pub fn with_timeouts(
        upstream: String,
        advertise: SocketAddr,
        connect_timeout: Duration,
        read_timeout: Duration,
    ) -> Self {
        Self {
            upstream,
            advertise,
            connect_timeout,
            read_timeout,
        }
    }

    pub fn forward_or_fallback(
        &self,
        frame: &Frame,
        fallback: impl FnOnce() -> Option<Vec<u8>>,
    ) -> Option<Vec<u8>> {
        match self.forward(frame) {
            Ok(response) => response,
            Err(error) => {
                eprintln!(
                    "gateway relay failed: {}",
                    error.to_string().replace(['\n', '\r'], " ")
                );
                fallback()
            }
        }
    }

    pub fn forward(&self, frame: &Frame) -> io::Result<Option<Vec<u8>>> {
        if frame.marker != 0 || Request::decode(frame.payload.as_slice()).is_err() {
            return Ok(None);
        }
        let address = self
            .upstream
            .to_socket_addrs()?
            .next()
            .ok_or_else(|| io::Error::other("no upstream address"))?;
        let mut stream = TcpStream::connect_timeout(&address, self.connect_timeout)?;
        stream.set_read_timeout(Some(self.read_timeout))?;
        stream.set_write_timeout(Some(self.connect_timeout))?;
        let bytes = encode_frame(frame.packet_id, frame.packet_index, &frame.payload)
            .ok_or_else(|| io::Error::other("request too large"))?;
        stream.write_all(&bytes)?;
        let response = read_frame(&mut stream)?
            .ok_or_else(|| io::Error::other("upstream closed connection"))?;
        rewrite(frame, response, self.advertise)
            .map(Some)
            .ok_or_else(|| io::Error::other("invalid upstream response"))
    }
}

fn rewrite(request: &Frame, response: Frame, address: SocketAddr) -> Option<Vec<u8>> {
    let (expected, ip_tag, port_tag) = match request.packet_id {
        10800 => (10801, 1, 2),
        10996 => (10997, 5, 6),
        _ => return None,
    };
    if response.marker != 0 || response.packet_id != expected {
        return None;
    }
    validate_response(expected, &response.payload)?;
    let mut message = WireMessage::parse(&response.payload)?;
    let mut ip_found = false;
    let mut port_found = false;
    for field in &mut message.fields {
        if field.tag == ip_tag {
            if let WireValue::LengthDelimited(value) = &mut field.value {
                std::str::from_utf8(value).ok()?;
                *value = address.ip().to_string().into_bytes();
                ip_found = true;
            } else {
                return None;
            }
        }
        if field.tag == port_tag {
            if let WireValue::Varint(value) = &mut field.value {
                *value = u64::from(address.port());
                port_found = true;
            } else {
                return None;
            }
        }
    }
    if !ip_found || !port_found {
        return None;
    }
    let payload = message.encode();
    validate_response(expected, &payload)?;
    encode_frame(expected, request.packet_index, &payload)
}

fn validate_response(id: u16, payload: &[u8]) -> Option<()> {
    let message = WireMessage::parse(payload)?;
    let required = match id {
        10801 => {
            Sc10801::decode(payload).ok()?;
            Sc10801::REQUIRED
        }
        10997 => {
            Sc10997::decode(payload).ok()?;
            Sc10997::REQUIRED
        }
        _ => return None,
    };
    required
        .iter()
        .all(|tag| message.fields.iter().any(|field| field.tag == *tag))
        .then_some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rewrites_destinations_preserving_order_and_other_fields() {
        for (id, response_id, ip, port) in [(10800, 10801, 1, 2), (10996, 10997, 5, 6)] {
            let request = Frame {
                marker: 0,
                packet_id: id,
                packet_index: 123,
                payload: vec![],
            };
            let fields = vec![
                shokaku_core::wire::WireField {
                    tag: 31,
                    value: WireValue::Varint(7),
                },
                shokaku_core::wire::WireField {
                    tag: ip,
                    value: WireValue::LengthDelimited(b"old".to_vec()),
                },
                shokaku_core::wire::WireField {
                    tag: port,
                    value: WireValue::Varint(80),
                },
                shokaku_core::wire::WireField {
                    tag: 30,
                    value: WireValue::LengthDelimited(b"hash".to_vec()),
                },
            ];
            let mut fields = fields;
            if id == 10800 {
                fields.extend(
                    [
                        (3, WireValue::LengthDelimited(b"url".to_vec())),
                        (7, WireValue::Varint(0)),
                        (8, WireValue::Varint(1)),
                        (9, WireValue::Varint(2)),
                    ]
                    .into_iter()
                    .map(|(tag, value)| shokaku_core::wire::WireField { tag, value }),
                );
            } else {
                fields.extend(
                    [
                        (1, WireValue::Varint(1)),
                        (2, WireValue::Varint(2)),
                        (3, WireValue::Varint(3)),
                        (4, WireValue::Varint(4)),
                        (7, WireValue::LengthDelimited(b"url".to_vec())),
                    ]
                    .into_iter()
                    .map(|(tag, value)| shokaku_core::wire::WireField { tag, value }),
                );
            }
            let response = Frame {
                marker: 0,
                packet_id: response_id,
                packet_index: 9,
                payload: WireMessage { fields }.encode(),
            };
            let result = rewrite(&request, response, "127.0.0.1:7777".parse().unwrap()).unwrap();
            let result = read_frame(&mut result.as_slice()).unwrap().unwrap();
            assert_eq!(result.packet_index, 123);
            let fields = WireMessage::parse(&result.payload).unwrap().fields;
            assert_eq!(
                fields.iter().map(|f| f.tag).collect::<Vec<_>>(),
                if id == 10800 {
                    vec![31, ip, port, 30, 3, 7, 8, 9]
                } else {
                    vec![31, ip, port, 30, 1, 2, 3, 4, 7]
                }
            );
            assert_eq!(fields[0].value, WireValue::Varint(7));
            assert_eq!(
                fields[1].value,
                WireValue::LengthDelimited(b"127.0.0.1".to_vec())
            );
            assert_eq!(fields[2].value, WireValue::Varint(7777));
            assert_eq!(
                fields[3].value,
                WireValue::LengthDelimited(b"hash".to_vec())
            );
        }
    }
    #[test]
    fn rejects_missing_or_invalid_required_fields() {
        for (id, payload) in [
            (
                10801,
                Sc10801 {
                    gateway_ip: "old".into(),
                    gateway_port: 80,
                    url: "url".into(),
                    version: vec![],
                    proxy_ip: None,
                    proxy_port: None,
                    is_ts: 0,
                    timestamp: 1,
                    monday_0oclock_timestamp: 2,
                    cdn_list: vec![],
                }
                .encode_to_vec(),
            ),
            (
                10997,
                Sc10997 {
                    version1: 1,
                    version2: 2,
                    version3: 3,
                    version4: 4,
                    gateway_ip: "old".into(),
                    gateway_port: 80,
                    url: "url".into(),
                }
                .encode_to_vec(),
            ),
        ] {
            let fields = WireMessage::parse(&payload).unwrap().fields;
            let required = if id == 10801 {
                Sc10801::REQUIRED
            } else {
                Sc10997::REQUIRED
            };
            for tag in required {
                let mut missing = fields.clone();
                missing.retain(|field| field.tag != *tag);
                assert!(validate_response(id, &WireMessage { fields: missing }.encode()).is_none());
                let mut invalid = fields.clone();
                invalid
                    .iter_mut()
                    .find(|field| field.tag == *tag)
                    .unwrap()
                    .value = WireValue::Fixed32([0; 4]);
                assert!(validate_response(id, &WireMessage { fields: invalid }.encode()).is_none());
            }
        }
    }
    #[test]
    fn rejects_invalid_responses() {
        let request = Frame {
            marker: 0,
            packet_id: 10800,
            packet_index: 1,
            payload: vec![],
        };
        let address = "127.0.0.1:1".parse().unwrap();
        for response in [
            Frame {
                marker: 1,
                packet_id: 10801,
                packet_index: 0,
                payload: vec![],
            },
            Frame {
                marker: 0,
                packet_id: 10997,
                packet_index: 0,
                payload: vec![],
            },
            Frame {
                marker: 0,
                packet_id: 10801,
                packet_index: 0,
                payload: vec![255],
            },
        ] {
            assert!(rewrite(&request, response, address).is_none());
        }
    }
}
