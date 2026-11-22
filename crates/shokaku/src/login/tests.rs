use super::*;
use crate::protocol::read_frame;
use argon2::{PasswordHasher, password_hash::SaltString};

fn frame<M: Message>(id: u16, message: M) -> Frame {
    Frame {
        packet_id: id,
        packet_index: 0xabcd,
        marker: 0,
        payload: message.encode_to_vec(),
    }
}

fn response(lobby: &Lobby, peer: SocketAddr, request: &Frame, id: u16) -> Option<Frame> {
    let bytes = lobby.dispatch(peer, request, &mut None)?;
    let output = read_frame(&mut bytes.as_slice()).unwrap().unwrap();
    assert_eq!(
        (output.packet_id, output.packet_index),
        (id, request.packet_index)
    );
    Some(output)
}

#[test]
fn lists_only_the_selected_region() {
    let address = "127.0.0.1:18100".parse().unwrap();
    for region in ["JP", "EN", "CN", "KR", "TW"] {
        let lobby = Lobby::new(Region::parse(region).unwrap(), address, None).unwrap();
        let request = frame(10_018, ListRequest { arg: Some(0) });
        let data = response(&lobby, address, &request, 10_019).unwrap().payload;
        let list = ListResponse::decode(data.as_slice()).unwrap();
        assert_eq!(list.servers.len(), 1);
        let server = &list.servers[0];
        assert_eq!(server.ids, [1]);
        assert_eq!(
            (&*server.ip, server.port, server.state),
            ("127.0.0.1", 18100, 0)
        );
        assert_eq!(server.name, format!("翔鶴 {region}"));
    }
    assert!(Region::parse("UNKNOWN").is_none());
}

#[test]
fn only_real_local_credentials_can_issue_a_single_use_ticket() {
    let salt = SaltString::encode_b64(b"shokaku-test-salt").unwrap();
    let password_hash = Argon2::default()
        .hash_password(b"test-account-password", &salt)
        .unwrap()
        .to_string();
    for region in [Region::Jp, Region::En, Region::Cn, Region::Kr, Region::Tw] {
        let account = LocalAccount::new(
            "player".into(),
            password_hash.clone(),
            NonZeroU32::new(7).unwrap(),
        )
        .unwrap();
        let peer = "127.0.0.1:61000".parse().unwrap();
        let lobby = Lobby::new(region, "127.0.0.1:18100".parse().unwrap(), Some(account)).unwrap();
        let authenticate = |login_type, password: &str| {
            let request = frame(
                10_020,
                LoginRequest {
                    login_type: Some(login_type),
                    account: Some("player".into()),
                    password: Some(password.into()),
                    check_key: Some(String::new()),
                },
            );
            let data = response(&lobby, peer, &request, 10_021).unwrap().payload;
            LoginResponse::decode(data.as_slice()).unwrap()
        };

        let wrong = authenticate(2, "wrong");
        assert_eq!(wrong.result, INVALID_PASSWORD);
        assert!(wrong.ticket.is_empty());
        let foreign = authenticate(1, "test-account-password");
        assert_eq!(foreign.result, INVALID_ACCOUNT);
        assert!(foreign.ticket.is_empty());

        let accepted = authenticate(2, "test-account-password");
        assert_eq!(
            (accepted.result, accepted.account_id, accepted.ticket.len()),
            (0, 7, 32)
        );
        let join = |account_id, ticket: String| {
            frame(
                10_022,
                JoinRequest {
                    account_id: Some(account_id),
                    ticket: Some(ticket),
                    platform: Some("0".into()),
                    server_id: Some(1),
                    check_key: Some(String::new()),
                    device_id: Some("local-test".into()),
                },
            )
        };
        let request = join(7, accepted.ticket.clone());
        assert!(response(&lobby, peer, &join(8, accepted.ticket), 10_023).is_none());
        assert!(response(&lobby, "127.0.0.2:61000".parse().unwrap(), &request, 10_023).is_none());
        let data = response(&lobby, peer, &request, 10_023).unwrap().payload;
        let joined = JoinResponse::decode(data.as_slice()).unwrap();
        assert_eq!((joined.result, joined.user_id), (0, 7));
        assert!(response(&lobby, peer, &request, 10_023).is_none());
    }
}
