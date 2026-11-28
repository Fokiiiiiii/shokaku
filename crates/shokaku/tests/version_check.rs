use prost::Message;
use shokaku::bootstrap::version_check::VersionCheckSettings;

#[test]
fn version_check_configuration_requires_a_usable_gateway_and_store() {
    let mut settings: VersionCheckSettings = serde_json::from_str(
        r#"{"region":"JP","version":[1,2,3,4],"gateway_address":"127.0.0.1:8123","store_urls":{"ios":"https://store.example/jp"}}"#,
    ).unwrap();
    assert!(settings.is_valid());
    settings.store_urls.clear();
    assert!(!settings.is_valid());
    settings.store_urls.insert("ios".into(), "invalid".into());
    assert!(!settings.is_valid());
    settings
        .store_urls
        .insert("ios".into(), "https://store.example/jp".into());
    settings.gateway_address = "0.0.0.0:8123".parse().unwrap();
    assert!(!settings.is_valid());
}
use shokaku::network::transport::serve;
use shokaku::protocol::{encode_frame, read_frame};
use std::io::Write;
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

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

#[test]
fn configured_version_check_answers_a_real_tcp_request() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let gateway_address = listener.local_addr().unwrap();
    let settings: VersionCheckSettings = serde_json::from_str(&format!(
        r#"{{"region":"JP","version":[1,2,3,4],"gateway_address":"{gateway_address}","store_urls":{{"ios":"https://store.example/jp"}}}}"#
    ))
    .unwrap();
    let (stop_tx, stop_rx) = mpsc::sync_channel(1);
    let server = thread::spawn(move || {
        serve(listener, stop_rx, move |_| {
            let settings = settings.clone();
            move |frame| {
                let response = settings.respond(&frame)?;
                encode_frame(response.packet_id, response.packet_index, &response.payload)
            }
        })
    });

    let mut client = TcpStream::connect(gateway_address).unwrap();
    client
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    let request = encode_frame(10996, 37, &[0x08, 0x00, 0x12, 0x03, b'i', b'o', b's']).unwrap();
    client.write_all(&request).unwrap();

    let response = read_frame(&mut client).unwrap().unwrap();
    assert_eq!(
        (response.marker, response.packet_id, response.packet_index),
        (0, 10997, 37)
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
        (
            1,
            2,
            3,
            4,
            "127.0.0.1",
            u32::from(gateway_address.port()),
            "https://store.example/jp"
        )
    );

    let request = encode_frame(10996, 38, &[]).unwrap();
    client.write_all(&request).unwrap();
    let response = read_frame(&mut client).unwrap().unwrap();
    assert_eq!((response.packet_id, response.packet_index), (10997, 38));
    assert_eq!(
        Sc10997::decode(response.payload.as_slice()).unwrap().url,
        "https://store.example/jp"
    );

    drop(client);
    stop_tx.send(()).unwrap();
    server.join().unwrap().unwrap();
}

#[test]
fn config_has_no_implicit_region_or_platform_values() {
    let settings: VersionCheckSettings = serde_json::from_str(
        r#"{"region":"CN","version":[1,2,3,4],"gateway_address":"127.0.0.1:8123","store_urls":{"android":"https://store.example/cn"}}"#,
    )
    .unwrap();

    assert_eq!(settings.region, "CN");
    assert_eq!(settings.store_urls.len(), 1);
    assert!(settings.store_urls.contains_key("android"));
    assert!(!settings.store_urls.contains_key("ios"));
}
