use super::{commander_lookup::AuthenticatedProfile, exercise, guild};
use crate::{login::Region, protocol::Frame};
use serde::Deserialize;
use std::{
    fs::File,
    io::{self, Read},
    path::Path,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlayerState {
    region: String,
    account_id: u32,
    commander_id: u32,
    exercise: exercise::ExerciseData,
    guild_membership: Membership,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Membership {
    NotJoined,
    Joined,
    Unknown,
}

impl PlayerState {
    pub fn load(
        path: impl AsRef<Path>,
        region: Region,
        profile: AuthenticatedProfile,
    ) -> io::Result<Self> {
        let invalid = || io::Error::new(io::ErrorKind::InvalidData, "invalid player state");
        let mut data = Vec::new();
        File::open(path)?.take(1_048_577).read_to_end(&mut data)?;
        if data.len() > 1_048_576 {
            return Err(invalid());
        }
        let state: Self = serde_json::from_slice(&data).map_err(|_| invalid())?;
        let matches_region = matches!(
            (Region::parse(&state.region), region),
            (Some(Region::Jp), Region::Jp)
                | (Some(Region::En), Region::En)
                | (Some(Region::Cn), Region::Cn)
                | (Some(Region::Kr), Region::Kr)
                | (Some(Region::Tw), Region::Tw)
        );
        if !matches_region
            || state.account_id != profile.account_id
            || state.commander_id != profile.commander_id
        {
            return Err(invalid());
        }
        Ok(state)
    }

    pub fn respond(&self, frame: &Frame, authenticated: Option<u32>) -> Option<Frame> {
        if authenticated != Some(self.account_id) {
            return None;
        }
        match frame.packet_id {
            18001 => exercise::handle(frame, Some(&self.exercise)),
            60037 => {
                let membership = match self.guild_membership {
                    Membership::NotJoined => guild::GuildMembership::NotJoined,
                    Membership::Joined => guild::GuildMembership::Joined,
                    Membership::Unknown => guild::GuildMembership::Unknown,
                };
                guild::handle(
                    frame,
                    guild::CommanderAuthentication::Authenticated,
                    membership,
                )
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::encode_frame;

    #[test]
    fn identity_and_go_wire() {
        let json = r#"{"region":"JP","account_id":190001,"commander_id":190001,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined"}"#;
        let mut missing: serde_json::Value = serde_json::from_str(json).unwrap();
        missing.as_object_mut().unwrap().remove("guild_membership");
        assert!(serde_json::from_value::<PlayerState>(missing).is_err());
        let path = std::env::temp_dir().join(format!("shokaku-player-test-{}", std::process::id()));
        std::fs::write(&path, json).unwrap();
        let profile = AuthenticatedProfile {
            account_id: 190001,
            commander_id: 190001,
            level: 1,
        };
        let state = PlayerState::load(&path, Region::Jp, profile).unwrap();
        assert!(PlayerState::load(&path, Region::En, profile).is_err());
        assert!(
            PlayerState::load(
                &path,
                Region::Jp,
                AuthenticatedProfile {
                    account_id: 190002,
                    ..profile
                }
            )
            .is_err()
        );
        assert!(
            PlayerState::load(
                &path,
                Region::Jp,
                AuthenticatedProfile {
                    commander_id: 190002,
                    ..profile
                }
            )
            .is_err()
        );
        std::fs::remove_file(path).unwrap();
        for (id, expected) in [
            (
                18001,
                &[0, 15, 0, 70, 82, 171, 205, 8, 0, 16, 0, 24, 5, 32, 0, 40, 3][..],
            ),
            (
                60037,
                &[
                    0, 53, 0, 234, 96, 171, 205, 10, 46, 10, 22, 8, 0, 16, 0, 24, 0, 34, 0, 40, 0,
                    50, 0, 58, 0, 64, 0, 72, 0, 80, 0, 88, 0, 34, 20, 8, 0, 18, 6, 8, 0, 16, 0, 24,
                    0, 24, 0, 40, 0, 48, 0, 56, 0, 64, 0,
                ][..],
            ),
        ] {
            let frame = Frame {
                marker: 0,
                packet_id: id,
                packet_index: 0xabcd,
                payload: vec![8, 0],
            };
            assert!(state.respond(&frame, None).is_none());
            assert!(state.respond(&frame, Some(190002)).is_none());
            let response = state.respond(&frame, Some(190001)).unwrap();
            assert_eq!(
                encode_frame(response.packet_id, response.packet_index, &response.payload).unwrap(),
                expected
            );
            let compressed = Frame { marker: 1, ..frame };
            assert!(state.respond(&compressed, Some(190001)).is_none());
        }
    }
}
