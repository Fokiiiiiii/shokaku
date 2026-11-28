use prost::Message;

const REQUEST_PACKET_ID: u16 = 10026;
const RESPONSE_PACKET_ID: u16 = 10027;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AuthenticatedProfile {
    pub account_id: u32,
    pub commander_id: u32,
    pub level: u32,
}

#[derive(Clone, PartialEq, Message)]
struct Cs10026 {
    #[prost(uint32, optional, tag = "1")]
    account_id: Option<u32>,
}

#[derive(Clone, PartialEq, Message)]
struct Sc10027 {
    #[prost(uint32, required, tag = "1")]
    user_id: u32,
    #[prost(uint32, required, tag = "2")]
    level: u32,
}

pub fn handle(
    frame: &crate::protocol::Frame,
    lookup: impl FnOnce(u32) -> Option<AuthenticatedProfile>,
) -> Option<crate::protocol::Frame> {
    if frame.marker != 0 || frame.packet_id != REQUEST_PACKET_ID {
        return None;
    }

    let request = Cs10026::decode(frame.payload.as_slice()).ok()?;
    let account_id = request.account_id?;
    let (user_id, level) = lookup(account_id)
        .filter(|profile| profile.account_id == account_id)
        .map_or((0, 0), |profile| (profile.commander_id, profile.level));
    let payload = Sc10027 { user_id, level }.encode_to_vec();

    Some(crate::protocol::Frame {
        marker: 0,
        packet_id: RESPONSE_PACKET_ID,
        packet_index: frame.packet_index,
        payload,
    })
}

#[cfg(test)]
mod tests {
    use super::{AuthenticatedProfile, Sc10027, handle};
    use crate::protocol::Frame;
    use prost::Message;

    fn request(marker: u8, packet_id: u16, packet_index: u16, account_id: u32) -> Frame {
        Frame {
            marker,
            packet_id,
            packet_index,
            payload: super::Cs10026 {
                account_id: Some(account_id),
            }
            .encode_to_vec(),
        }
    }

    #[test]
    fn returns_authenticated_commander_for_matching_account() {
        let response = handle(&request(0, 10026, 43, 7), |_| {
            Some(AuthenticatedProfile {
                account_id: 7,
                commander_id: 31,
                level: 88,
            })
        })
        .unwrap();

        assert_eq!(
            (response.marker, response.packet_id, response.packet_index),
            (0, 10027, 43)
        );
        let body = Sc10027::decode(response.payload.as_slice()).unwrap();
        assert_eq!((body.user_id, body.level), (31, 88));
    }

    #[test]
    fn returns_no_profile_when_account_is_missing_or_does_not_match() {
        for profile in [
            None,
            Some(AuthenticatedProfile {
                account_id: 8,
                commander_id: 31,
                level: 88,
            }),
        ] {
            let response = handle(&request(0, 10026, 1, 7), |_| profile).unwrap();
            let body = Sc10027::decode(response.payload.as_slice()).unwrap();
            assert_eq!((body.user_id, body.level), (0, 0));
        }
    }

    #[test]
    fn ignores_wrong_compressed_and_malformed_frames() {
        let profile = Some(AuthenticatedProfile {
            account_id: 7,
            commander_id: 31,
            level: 88,
        });
        assert!(handle(&request(0, 10025, 1, 7), |_| profile).is_none());
        assert!(handle(&request(1, 10026, 1, 7), |_| profile).is_none());

        let mut malformed = request(0, 10026, 1, 7);
        malformed.payload.clear();
        assert!(handle(&malformed, |_| profile).is_none());
    }
}
