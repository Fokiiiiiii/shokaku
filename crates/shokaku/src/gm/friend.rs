use crate::{
    gm::command as gm,
    login::Region,
    network::router::{Commander, Ctx, Reply},
    proto::{
        Cs50105, DetailInfo, Displayinfo, FriendInfo, MsgInfo, PlayerInfo, Sc50000, Sc50104,
        Sc50106,
    },
};
use prost::Message;

pub(crate) const ID: u32 = 114154;
pub(crate) const NAME: &str = "翔鶴";
const LEVEL: u32 = 810;
const ICON: u32 = 307051;
const SKIN: u32 = 307053;
const MESSAGE_CHARS: usize = 96;

fn display() -> Displayinfo {
    Displayinfo {
        icon: ICON,
        skin: SKIN,
        ..Default::default()
    }
}

fn manifesto(region: Region) -> String {
    match region {
        Region::Jp => "/helpで一覧",
        Region::En => "/help for commands",
        Region::Cn => "/help查看命令",
        Region::Tw => "/help查看指令",
        Region::Kr => "/help로 명령 보기",
    }
    .into()
}

pub(crate) fn friend(region: Region) -> FriendInfo {
    FriendInfo {
        id: ID,
        name: NAME.into(),
        lv: LEVEL,
        online: 1,
        adv: manifesto(region),
        display: Some(display()),
        ..Default::default()
    }
}

pub(crate) fn profile(region: Region) -> DetailInfo {
    DetailInfo {
        id: ID,
        name: NAME.into(),
        lv: LEVEL,
        online: 1,
        adv: manifesto(region),
        display: Some(display()),
        ..Default::default()
    }
}

pub(crate) fn project(payload: &[u8], region: Region) -> Option<Vec<u8>> {
    let mut message = Sc50000::decode(payload).ok()?;
    message.friend_list.retain(|profile| profile.id != ID);
    message
        .request_list
        .retain(|request| request.player.id != ID);
    message.friend_list.insert(0, friend(region));
    Some(message.encode_to_vec())
}

pub(crate) fn message_parts(text: &str) -> impl Iterator<Item = String> + '_ {
    text.lines().flat_map(|line| {
        line.chars()
            .collect::<Vec<_>>()
            .chunks(MESSAGE_CHARS)
            .map(|chunk| chunk.iter().collect::<String>())
            .collect::<Vec<_>>()
    })
}

pub(crate) fn message(ctx: &Ctx<'_>, commander: Commander, request: Cs50105) -> Reply<Sc50106> {
    let command = gm::execute(ctx, commander, &request.content);
    let mut reply = Reply {
        response: Sc50106 { result: 0 },
        pushes: command.pushes,
    };
    for content in message_parts(command.response.msg.as_deref().unwrap_or_default()) {
        reply = reply.with_push(
            50104,
            &Sc50104 {
                msg: MsgInfo {
                    player: PlayerInfo {
                        id: ID,
                        name: NAME.into(),
                        lv: LEVEL,
                        display: Some(display()),
                    },
                    content,
                    timestamp: ctx.clock.unix_seconds(),
                },
            },
        );
    }
    reply
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        login::{Region, new_account},
        network::router::FixedClock,
        network::session::Session,
        proto::{Sc11003, Sc50012},
        protocol::{Frame, read_frame},
    };

    #[test]
    fn gm_friend_appears_on_login_answers_messages_and_cannot_be_deleted() {
        let clock = FixedClock(1_700_000_000);
        let mut snapshot = new_account::generate_created_without_data(
            new_account::NewAccount {
                account_id: 1,
                name: "Commander".into(),
                ship_id: 301051,
                now: clock.0,
            },
            Region::Jp,
        )
        .unwrap();
        let login = Frame {
            marker: 0,
            packet_id: 11001,
            packet_index: 1,
            payload: vec![8, 1],
        };
        for enabled in [false, true] {
            snapshot.set_gm(enabled);
            let sync = snapshot.respond(1, &login).unwrap();
            let mut bytes = sync.as_slice();
            let mut profile = None;
            let mut friends = None;
            while let Some(frame) = read_frame(&mut bytes).unwrap() {
                match frame.packet_id {
                    11003 => profile = Sc11003::decode(frame.payload.as_slice()).ok(),
                    50000 => friends = Sc50000::decode(frame.payload.as_slice()).ok(),
                    _ => {}
                }
            }
            assert_eq!(profile.unwrap().gm_flag, u32::from(enabled));
            assert_eq!(
                friends.unwrap().friend_list,
                enabled
                    .then(|| friend(Region::Jp))
                    .into_iter()
                    .collect::<Vec<_>>()
            );
        }
        let ctx = Ctx {
            snapshot: Some(&snapshot),
            player_state: None,
            grant: None,
            gamedata: None,
            clock: &clock,
        };
        let mut session = Session::new("127.0.0.1:1234".parse().unwrap());
        session.authenticated = Some(1);
        let help = Frame {
            marker: 0,
            packet_id: 50105,
            packet_index: 2,
            payload: Cs50105 {
                id: ID,
                content: "／HeLP".into(),
            }
            .encode_to_vec(),
        };
        let router = crate::network::routes::router();
        let disabled = crate::network::routes::router_with_gm(false)
            .dispatch_all(&ctx, &session, &help)
            .unwrap();
        assert_eq!(disabled.len(), 1);
        assert_eq!(disabled[0].packet_id, 50106);
        assert_ne!(
            Sc50106::decode(disabled[0].payload.as_slice())
                .unwrap()
                .result,
            0
        );
        let frames = router.dispatch_all(&ctx, &session, &help).unwrap();
        assert_eq!(frames[0].packet_id, 50106);
        assert_eq!(
            Sc50106::decode(frames[0].payload.as_slice())
                .unwrap()
                .result,
            0
        );
        let mut text = Vec::new();
        for frame in &frames[1..] {
            assert_eq!((frame.packet_id, frame.packet_index), (50104, 0));
            let msg = Sc50104::decode(frame.payload.as_slice()).unwrap().msg;
            assert_eq!(
                (msg.player.id, msg.player.lv, msg.timestamp),
                (ID, LEVEL, clock.0)
            );
            assert_eq!(msg.player.display, Some(display()));
            assert!(msg.content.chars().count() <= MESSAGE_CHARS);
            text.push(msg.content);
        }
        assert!(text.join("\n").contains("/chapter clear 1-1 7-4"));
        let delete = Frame {
            packet_id: 50011,
            payload: crate::proto::Cs50011 { id: ID }.encode_to_vec(),
            ..help
        };
        let frames = router.dispatch_all(&ctx, &session, &delete).unwrap();
        assert_eq!(frames.len(), 1);
        assert_eq!(frames[0].packet_id, 50012);
        assert_eq!(
            Sc50012::decode(frames[0].payload.as_slice())
                .unwrap()
                .result,
            9
        );
    }
}
