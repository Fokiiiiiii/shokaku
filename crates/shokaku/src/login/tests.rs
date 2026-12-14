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
        assert_eq!(
            (
                server.tag_state,
                server.sort,
                server.proxy_ip.as_deref(),
                server.proxy_port
            ),
            (Some(0), Some(1), Some(""), Some(0))
        );
    }
    assert!(Region::parse("UNKNOWN").is_none());
}

#[test]
fn login_join_and_reconnect_tickets() {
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
                    arg1: Some("player".into()),
                    arg2: Some(password.into()),
                    arg3: None,
                    arg4: None,
                    check_key: Some(String::new()),
                    device: Some(11),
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
        assert_eq!(
            JoinResponse::decode(
                response(&lobby, peer, &join(8, accepted.ticket), 10_023)
                    .unwrap()
                    .payload
                    .as_slice()
            )
            .unwrap()
            .result,
            1
        );
        assert_eq!(
            JoinResponse::decode(
                response(&lobby, "127.0.0.2:61000".parse().unwrap(), &request, 10_023)
                    .unwrap()
                    .payload
                    .as_slice()
            )
            .unwrap()
            .result,
            1
        );
        let data = response(&lobby, peer, &request, 10_023).unwrap().payload;
        let joined = JoinResponse::decode(data.as_slice()).unwrap();
        assert_eq!((joined.result, joined.user_id), (0, 7));
        assert_ne!(
            joined.ticket,
            JoinRequest::decode(request.payload.as_slice())
                .unwrap()
                .ticket
                .unwrap()
        );
        let retry = || {
            let data = response(&lobby, peer, &request, 10_023).unwrap().payload;
            JoinResponse::decode(data.as_slice()).unwrap()
        };
        assert_eq!(retry().ticket, joined.ticket);
        {
            let mut pending = lobby.ticket.lock().unwrap();
            pending.as_mut().unwrap().previous.as_mut().unwrap().expires = Instant::now();
        }
        assert_eq!(retry().result, 1);
        let reconnect = join(7, joined.ticket);
        for _ in 0..2 {
            let data = response(&lobby, peer, &reconnect, 10_023).unwrap().payload;
            assert_eq!(JoinResponse::decode(data.as_slice()).unwrap().result, 0);
        }
        lobby.ticket.lock().unwrap().as_mut().unwrap().expires = Instant::now();
        let data = response(&lobby, peer, &reconnect, 10_023).unwrap().payload;
        assert_eq!(JoinResponse::decode(data.as_slice()).unwrap().result, 1);
    }
}

#[test]
fn sdk_login_checks_identity_and_issues_ip_bound_join_ticket() {
    let sdk = SdkAccount::new(
        "yostarjp".into(),
        "36981240015".into(),
        NonZeroU32::new(190001).unwrap(),
    )
    .unwrap();
    let address = "0.0.0.0:18100".parse().unwrap();
    let lobby = Lobby::with_sdk_advertised_address(Region::Jp, address, sdk);
    let peer = "192.168.1.22:61000".parse().unwrap();
    let sdk_request =
        |login_type, channel: &str, uid: &str, token: Option<&str>, check_key: &str| {
            frame(
                10_020,
                LoginRequest {
                    login_type: Some(login_type),
                    arg1: Some(channel.to_owned()),
                    arg2: Some(uid.to_owned()),
                    arg3: token.map(str::to_owned),
                    arg4: Some("0".into()),
                    check_key: Some(check_key.to_owned()),
                    device: Some(11),
                },
            )
        };
    let valid_key = "9e43e85be71808575ebf1212a87a88a1";
    let accepted = LoginResponse::decode(
        response(
            &lobby,
            peer,
            &sdk_request(
                1,
                "yostarjp",
                "36981240015",
                Some("t".repeat(40).as_str()),
                valid_key,
            ),
            10_021,
        )
        .unwrap()
        .payload
        .as_slice(),
    )
    .unwrap();
    assert_eq!(
        (accepted.result, accepted.account_id, accepted.ticket.len()),
        (0, 190001, 32)
    );

    let join_request = frame(
        10_022,
        JoinRequest {
            account_id: Some(190001),
            ticket: Some(accepted.ticket),
            platform: Some("0".into()),
            server_id: Some(1),
            check_key: Some(String::new()),
            device_id: Some("test".into()),
        },
    );
    let joined = JoinResponse::decode(
        response(&lobby, peer, &join_request, 10_023)
            .unwrap()
            .payload
            .as_slice(),
    )
    .unwrap();
    assert_eq!((joined.result, joined.user_id), (0, 190001));
    assert_eq!(
        JoinResponse::decode(
            response(
                &lobby,
                "192.168.1.23:61000".parse().unwrap(),
                &join_request,
                10_023,
            )
            .unwrap()
            .payload
            .as_slice(),
        )
        .unwrap()
        .result,
        1
    );

    let token = "token";
    for (kind, channel, uid, key, supplied_token) in [
        (1, "yostarjp", "36981240016", valid_key, Some(token)),
        (1, "yostarcn", "36981240015", valid_key, Some(token)),
        (
            1,
            "yostarjp",
            "36981240015",
            "00000000000000000000000000000000",
            Some(token),
        ),
        (1, "yostarjp", "36981240015", valid_key, None),
        (1, "yostarjp", "36981240015", valid_key, Some("")),
        (
            1,
            "yostarjp",
            "36981240015",
            valid_key,
            Some(&"x".repeat(513)),
        ),
        (0, "yostarjp", "36981240015", valid_key, Some(token)),
        (3, "yostarjp", "36981240015", valid_key, Some(token)),
    ] {
        let token_ref = supplied_token;
        let request = sdk_request(kind, channel, uid, token_ref, key);
        let reply = LoginResponse::decode(
            response(&lobby, peer, &request, 10_021)
                .unwrap()
                .payload
                .as_slice(),
        )
        .unwrap();
        assert_eq!(reply.result, INVALID_ACCOUNT);
        assert!(reply.ticket.is_empty());
    }
}

#[test]
fn trusted_sdk_login_accepts_any_valid_uid_on_configured_channel() {
    let sdk = SdkAccount::new(
        "yostarjp".into(),
        "12345".into(),
        NonZeroU32::new(42).unwrap(),
    )
    .unwrap()
    .with_trusted_uid();
    let address = "127.0.0.1:18080".parse().unwrap();
    let lobby = Lobby::with_sdk_advertised_address(Region::Jp, address, sdk);
    for (channel, uid, result) in [
        ("yostarjp", "12345", 0),
        ("yostarjp", "12346", 0),
        ("yostarcn", "12345", INVALID_ACCOUNT),
    ] {
        let request = frame(
            10_020,
            LoginRequest {
                login_type: Some(1),
                arg1: Some(channel.into()),
                arg2: Some(uid.into()),
                arg3: Some("opaque".repeat(100)),
                arg4: Some("0".into()),
                check_key: None,
                device: Some(11),
            },
        );
        let reply = response(&lobby, address, &request, 10_021).unwrap();
        let reply = LoginResponse::decode(reply.payload.as_slice()).unwrap();
        assert_eq!(reply.result, result);
        assert_eq!(reply.ticket.is_empty(), result != 0);
        if result == 0 {
            assert_eq!(reply.account_id, 42);
        }
    }
}

#[test]
fn md5_matches_known_vector() {
    assert_eq!(
        md5_hex(b"yostarjpdettimrepsignihtyrevednaeurtsignihton"),
        "9e43e85be71808575ebf1212a87a88a1"
    );
}

#[test]
fn gateway_switch_returns_advertised_address() {
    use shokaku_core::proto::{Cs10802, Sc10803};
    let address = "127.0.0.1:18100".parse().unwrap();
    let lobby = Lobby::new(Region::Jp, address, None).unwrap();
    let req = frame(
        10802,
        Cs10802 {
            state: 0,
            platform: 1,
        },
    );
    let data = response(&lobby, address, &req, 10803).unwrap().payload;
    let result = Sc10803::decode(data.as_slice()).unwrap();
    assert_eq!(
        (result.gateway_ip.as_str(), result.gateway_port),
        ("127.0.0.1", 18100)
    );
}
