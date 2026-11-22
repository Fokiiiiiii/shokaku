use std::{collections::HashMap, net::SocketAddr};

use prost::Message;

const REQUEST_PACKET_ID: u16 = 10996;
const RESPONSE_PACKET_ID: u16 = 10997;

pub struct VersionCheckConfig<'a> {
    pub region: &'a str,
    pub version: [u32; 4],
    pub bind_address: SocketAddr,
    pub store_urls: &'a HashMap<String, String>,
}

#[derive(Clone, PartialEq, Message)]
struct Cs10996 {
    #[prost(uint32, optional, tag = "1")]
    state: Option<u32>,
    #[prost(string, optional, tag = "2")]
    platform: Option<String>,
}

#[derive(Clone, PartialEq, Message)]
struct Sc10997 {
    #[prost(uint32, required, tag = "1")]
    version1: u32,
    #[prost(uint32, required, tag = "2")]
    version2: u32,
    #[prost(uint32, required, tag = "3")]
    version3: u32,
    #[prost(uint32, required, tag = "4")]
    version4: u32,
    #[prost(string, required, tag = "5")]
    gateway_ip: String,
    #[prost(uint32, required, tag = "6")]
    gateway_port: u32,
    #[prost(string, required, tag = "7")]
    url: String,
}

#[derive(Clone, serde::Deserialize)]
pub struct VersionCheckSettings {
    pub region: String,
    pub version: [u32; 4],
    pub gateway_address: SocketAddr,
    pub store_urls: HashMap<String, String>,
}

impl VersionCheckSettings {
    pub fn respond(&self, frame: &crate::protocol::Frame) -> Option<crate::protocol::Frame> {
        handle(
            frame,
            &VersionCheckConfig {
                region: &self.region,
                version: self.version,
                bind_address: self.gateway_address,
                store_urls: &self.store_urls,
            },
        )
    }
}

pub fn handle(
    frame: &crate::protocol::Frame,
    config: &VersionCheckConfig<'_>,
) -> Option<crate::protocol::Frame> {
    if frame.marker != 0
        || frame.packet_id != REQUEST_PACKET_ID
        || config.region.is_empty()
        || config.region.trim() != config.region
        || config.bind_address.ip().is_unspecified()
        || config.bind_address.port() == 0
    {
        return None;
    }

    let request = Cs10996::decode(frame.payload.as_slice()).ok()?;
    request.state?;
    let platform = request.platform.as_deref()?;
    if platform.is_empty() {
        return None;
    }
    let url = config.store_urls.get(platform)?;
    if !valid_store_url(url) {
        return None;
    }

    let [version1, version2, version3, version4] = config.version;
    let payload = Sc10997 {
        version1,
        version2,
        version3,
        version4,
        gateway_ip: config.bind_address.ip().to_string(),
        gateway_port: u32::from(config.bind_address.port()),
        url: url.clone(),
    }
    .encode_to_vec();

    Some(crate::protocol::Frame {
        marker: 0,
        packet_id: RESPONSE_PACKET_ID,
        packet_index: frame.packet_index,
        payload,
    })
}

pub(crate) fn valid_store_url(url: &str) -> bool {
    if url.bytes().any(|byte| byte.is_ascii_whitespace()) {
        return false;
    }
    let Some((scheme, rest)) = url.split_once("://") else {
        return false;
    };
    matches!(scheme, "http" | "https")
        && !rest
            .split(['/', '?', '#'])
            .next()
            .unwrap_or_default()
            .is_empty()
}

#[cfg(test)]
mod tests {
    use super::{Cs10996, Sc10997, VersionCheckConfig, handle};
    use crate::protocol::Frame;
    use prost::Message;
    use std::{collections::HashMap, net::SocketAddr};

    fn config<'a>(
        region: &'a str,
        bind_address: SocketAddr,
        store_urls: &'a HashMap<String, String>,
    ) -> VersionCheckConfig<'a> {
        VersionCheckConfig {
            region,
            version: [9, 8, 7, 6],
            bind_address,
            store_urls,
        }
    }

    fn request(marker: u8, packet_id: u16, state: Option<u32>, platform: Option<&str>) -> Frame {
        Frame {
            marker,
            packet_id,
            packet_index: 42,
            payload: Cs10996 {
                state,
                platform: platform.map(str::to_owned),
            }
            .encode_to_vec(),
        }
    }

    fn valid_config<'a>(store_urls: &'a HashMap<String, String>) -> VersionCheckConfig<'a> {
        config("cn", "192.0.2.8:8123".parse().unwrap(), store_urls)
    }

    #[test]
    fn returns_configured_version_gateway_and_platform_url() {
        let urls = HashMap::from([("ios".to_owned(), "https://store.example/app".to_owned())]);
        let response = handle(
            &request(0, 10996, Some(0), Some("ios")),
            &valid_config(&urls),
        )
        .unwrap();

        assert_eq!(
            (response.marker, response.packet_id, response.packet_index),
            (0, 10997, 42)
        );
        let body = Sc10997::decode(response.payload.as_slice()).unwrap();
        assert_eq!(
            (
                body.version1,
                body.version2,
                body.version3,
                body.version4,
                body.gateway_ip.as_str(),
                body.gateway_port,
                body.url.as_str()
            ),
            (9, 8, 7, 6, "192.0.2.8", 8123, "https://store.example/app")
        );
    }

    #[test]
    fn ignores_missing_compressed_wrong_and_malformed_request_fields() {
        let urls = HashMap::from([("ios".to_owned(), "https://store.example/app".to_owned())]);
        let config = valid_config(&urls);

        assert!(handle(&request(1, 10996, Some(0), Some("ios")), &config).is_none());
        assert!(handle(&request(0, 10995, Some(0), Some("ios")), &config).is_none());
        assert!(handle(&request(0, 10996, None, Some("ios")), &config).is_none());
        assert!(handle(&request(0, 10996, Some(0), None), &config).is_none());

        let mut malformed = request(0, 10996, Some(0), Some("ios"));
        malformed.payload = vec![0xff];
        assert!(handle(&malformed, &config).is_none());
    }

    #[test]
    fn ignores_unconfigured_platform_or_invalid_gateway_and_url() {
        let urls = HashMap::from([("ios".to_owned(), "not-a-url".to_owned())]);
        assert!(
            handle(
                &request(0, 10996, Some(0), Some("android")),
                &valid_config(&urls)
            )
            .is_none()
        );
        assert!(
            handle(
                &request(0, 10996, Some(0), Some("ios")),
                &valid_config(&urls)
            )
            .is_none()
        );

        let empty_urls =
            HashMap::from([("ios".to_owned(), "https://store.example/app".to_owned())]);
        for address in ["0.0.0.0:8123", "192.0.2.8:0", "[::]:8123"] {
            assert!(
                handle(
                    &request(0, 10996, Some(0), Some("ios")),
                    &config("cn", address.parse().unwrap(), &empty_urls)
                )
                .is_none()
            );
        }
        assert!(
            handle(
                &request(0, 10996, Some(0), Some("ios")),
                &config("", "192.0.2.8:8123".parse().unwrap(), &empty_urls)
            )
            .is_none()
        );
    }
}
