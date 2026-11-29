use shokaku::network::transport::{
    parse_listen_addresses, serve, serve_many, serve_many_with_pushes,
};
use shokaku::protocol::{encode_frame, read_frame};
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
    let server = crate::support::ServerThread::spawn(move |stop_rx| {
        serve(listener, stop_rx, |_| {
            |frame| encode_frame(frame.packet_id + 1, frame.packet_index, &frame.payload)
        })
    });

    let mut invalid = TcpStream::connect(address).unwrap();
    invalid
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    invalid.write_all(&[0, 4]).unwrap();
    match invalid.read(&mut [0]) {
        Ok(0) => {}
        Err(error) if error.kind() == ErrorKind::ConnectionReset => {}
        result => panic!("invalid frame did not close the connection: {result:?}"),
    }
    drop(invalid);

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

    server.stop();
    assert_eq!(client.read(&mut [0]).unwrap(), 0);
    drop(client);
    server.join().unwrap().unwrap();
    assert!(TcpStream::connect(address).is_err());
}

#[test]
fn invalid_frame_closes_connection_while_push_writer_is_retained() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let (writer_tx, writer_rx) = mpsc::channel();
    let server = crate::support::ServerThread::spawn(move |stop_rx| {
        serve_many_with_pushes(vec![listener], stop_rx, None, move |_, writer| {
            writer_tx.send(writer).unwrap();
            |_| None
        })
    });

    let mut client = TcpStream::connect(address).unwrap();
    let writer = writer_rx.recv_timeout(Duration::from_secs(5)).unwrap();
    client
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    client.write_all(&[0, 4]).unwrap();
    assert_eq!(client.read(&mut [0]).unwrap(), 0);
    drop(writer);

    server.stop();
    server.join().unwrap().unwrap();
}

#[test]
fn parses_listen_addresses() {
    assert_eq!(
        parse_listen_addresses("127.0.0.1:7000").unwrap(),
        ["127.0.0.1:7000".parse().unwrap()]
    );
    assert_eq!(
        parse_listen_addresses("127.0.0.1:7000,[::1]:80").unwrap(),
        [
            "127.0.0.1:7000".parse().unwrap(),
            "[::1]:80".parse().unwrap()
        ]
    );
    for value in [
        "",
        ",127.0.0.1:80",
        "127.0.0.1:80,",
        "localhost:80",
        "127.0.0.1:80,127.0.0.1:80",
    ] {
        assert_eq!(
            parse_listen_addresses(value).unwrap_err().kind(),
            ErrorKind::InvalidInput
        );
    }
    let too_many = (0..9)
        .map(|port| format!("127.0.0.1:{}", port + 1))
        .collect::<Vec<_>>()
        .join(",");
    assert_eq!(
        parse_listen_addresses(&too_many).unwrap_err().kind(),
        ErrorKind::InvalidInput
    );
}

#[test]
fn serves_multiple_listeners_and_stops_all_connections() {
    let listeners = (0..2)
        .map(|_| TcpListener::bind("127.0.0.1:0").unwrap())
        .collect::<Vec<_>>();
    let addresses = listeners
        .iter()
        .map(|listener| listener.local_addr().unwrap())
        .collect::<Vec<_>>();
    let server = crate::support::ServerThread::spawn(move |stop_rx| {
        serve_many(listeners, stop_rx, |_| {
            |frame| encode_frame(frame.packet_id + 1, frame.packet_index, &frame.payload)
        })
    });
    let mut clients = addresses
        .iter()
        .map(|address| {
            let mut client = TcpStream::connect(address).unwrap();
            client
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let request = encode_frame(10_100, 7, b"").unwrap();
            client.write_all(&request).unwrap();
            let mut response = [0; 7];
            client.read_exact(&mut response).unwrap();
            assert_eq!(response.as_slice(), encode_frame(10_101, 7, b"").unwrap());
            client
        })
        .collect::<Vec<_>>();
    server.stop();
    for client in &mut clients {
        assert_eq!(client.read(&mut [0]).unwrap(), 0);
    }
    drop(clients);
    server.join().unwrap().unwrap();
}

#[test]
fn connection_limit_is_shared_between_listeners() {
    let listeners = (0..2)
        .map(|_| TcpListener::bind("127.0.0.1:0").unwrap())
        .collect::<Vec<_>>();
    let addresses = listeners
        .iter()
        .map(|listener| listener.local_addr().unwrap())
        .collect::<Vec<_>>();
    let server = crate::support::ServerThread::spawn(move |stop_rx| {
        serve_many(listeners, stop_rx, |_| |_| None)
    });
    let mut clients = (0..64)
        .map(|index| TcpStream::connect(addresses[index % 2]).unwrap())
        .collect::<Vec<_>>();
    thread::sleep(Duration::from_millis(100));
    let mut overflow = TcpStream::connect(addresses[1]).unwrap();
    overflow
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    assert_eq!(overflow.read(&mut [0]).unwrap(), 0);
    server.stop();
    for client in &mut clients {
        client
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        assert_eq!(client.read(&mut [0]).unwrap(), 0);
    }
    drop(clients);
    server.join().unwrap().unwrap();
}
