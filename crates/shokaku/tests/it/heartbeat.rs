use shokaku::network::heartbeat::dispatch;
use shokaku::protocol::Frame;

#[test]
fn matches_go_heartbeat_and_keeps_request_index() {
    let mut request = Frame {
        marker: 0,
        packet_id: 10_100,
        packet_index: 0xabcd,
        payload: vec![0x08, 0x01],
    };
    assert_eq!(
        dispatch(&request),
        Some(vec![0x00, 0x07, 0x00, 0x27, 0x75, 0xab, 0xcd, 0x08, 0x00])
    );
    request = Frame {
        marker: 0,
        packet_id: 10_110,
        packet_index: 0xabce,
        payload: Vec::new(),
    };
    assert_eq!(dispatch(&request), None);
}
