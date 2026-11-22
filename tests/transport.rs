use shokaku::protocol::{encode_frame, read_frame};
use shokaku::transport::serve;
use std::io::{ErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

#[test]
fn reads_wire_fields_and_multiple_frames() {
    let bytes = [
        0, 7, 0x81, 0x12, 0x34, 0xab, 0xcd, 0x11, 0x22, 0, 5, 0, 0, 1, 0, 2,
    ];
    let mut bytes = (&bytes[..4]).chain(&bytes[4..8]).chain(&bytes[8..]);
    let first = read_frame(&mut bytes).unwrap().unwrap();
    assert_eq!(
        (first.marker, first.packet_id, first.packet_index),
        (0x81, 0x1234, 0xabcd)
    );
    assert_eq!(first.payload, [0x11, 0x22]);
    let second = read_frame(&mut bytes).unwrap().unwrap();
    assert_eq!(
        (second.marker, second.packet_id, second.packet_index),
        (0, 1, 2)
    );
    assert!(second.payload.is_empty());
    assert!(read_frame(&mut bytes).unwrap().is_none());
}

#[test]
fn rejects_truncated_and_invalid_frames() {
    for input in [&[0][..], &[0, 5, 0][..]] {
        assert_eq!(
            read_frame(&mut &input[..]).unwrap_err().kind(),
            ErrorKind::UnexpectedEof
        );
    }
    for length in 0..5 {
        assert_eq!(
            read_frame(&mut &[0, length][..]).unwrap_err().kind(),
            ErrorKind::InvalidData
        );
    }
    let payload = vec![0x55; 65_530];
    let bytes = encode_frame(65535, 65535, &payload).unwrap();
    let frame = read_frame(&mut bytes.as_slice()).unwrap().unwrap();
    assert_eq!((frame.packet_id, frame.packet_index), (65535, 65535));
    assert_eq!(frame.payload, payload);
}

#[test]
fn serves_split_frames_and_stops_with_active_connections() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let (stop_tx, stop_rx) = mpsc::sync_channel(1);
    let server = thread::spawn(move || {
        serve(listener, stop_rx, |_| {
            |frame| encode_frame(frame.packet_id + 1, frame.packet_index, &frame.payload)
        })
    });

    let mut invalid = TcpStream::connect(address).unwrap();
    invalid
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    invalid.write_all(&[0, 4]).unwrap();
    assert_eq!(invalid.read(&mut [0]).unwrap(), 0);

    let mut client = TcpStream::connect(address).unwrap();
    client
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    let bytes = encode_frame(7, 5, b"ok").unwrap();
    client.write_all(&bytes[..1]).unwrap();
    client.write_all(&bytes[1..]).unwrap();
    let mut reply = [0; 9];
    client.read_exact(&mut reply).unwrap();
    assert_eq!(reply.as_slice(), encode_frame(8, 5, b"ok").unwrap());

    stop_tx.send(()).unwrap();
    assert_eq!(client.read(&mut [0]).unwrap(), 0);
    server.join().unwrap().unwrap();
    assert!(TcpStream::connect(address).is_err());
}
