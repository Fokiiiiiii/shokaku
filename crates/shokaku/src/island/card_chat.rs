use crate::network::router::{Commander, Ctx, Reply};
use crate::proto::*;
use prost::Message;

const DEFAULT_PHOTO: u32 = 4001;
const MAX_PICTURE_BYTES: usize = 1024;
const MAX_CHAT_CHARS: usize = 200;

macro_rules! packet {
    ($name:ident, $req:ty, $resp:ty, $id:expr) => {
        pub struct $name;
        impl crate::packet::Packet for $name {
            const REQUEST: u16 = $id;
            const RESPONSE: u16 = $id + 1;
            type Request = $req;
            type Response = $resp;
        }
    };
}
packet!(Themes, Cs21321, Sc21322, 21321);
packet!(Chat, Cs21323, Sc21324, 21323);
packet!(Card, Cs21326, Sc21327, 21326);
packet!(Photo, Cs21328, Sc21329, 21328);

pub fn themes(ctx: &Ctx<'_>, commander: Commander, req: Cs21321) -> Option<Sc21322> {
    let theme_list = ctx.player_state?.read(Some(commander.0), |doc| {
        if req.id == doc.commander_id {
            doc.island_themes
                .as_ref()
                .map(|s| s.list())
                .unwrap_or_default()
        } else {
            vec![]
        }
    })?;
    Some(Sc21322 { theme_list })
}

pub fn chat(ctx: &Ctx<'_>, commander: Commander, req: Cs21323) -> Option<Reply<Sc21324>> {
    let valid = ctx.player_state?.read(Some(commander.0), |doc| {
        super::presence::matches_island(doc, req.island_id)
            && !req.content.is_empty()
            && req.content.chars().count() <= MAX_CHAT_CHARS
    })?;
    let response = Sc21324 {
        result: u32::from(!valid),
        tip: String::new(),
    };
    Some(if valid {
        Reply::from(response).with_push(
            21325,
            &Sc21325 {
                island_id: req.island_id,
                user_id: commander.0,
                content: req.content,
            },
        )
    } else {
        response.into()
    })
}

pub fn card(ctx: &Ctx<'_>, commander: Commander, req: Cs21326) -> Option<Sc21327> {
    ctx.player_state?.read(Some(commander.0), |doc| {
        let own = req.user_id == doc.commander_id;
        let own_snapshot = doc
            .island
            .as_ref()
            .and_then(|s| Sc21201::decode(s.snapshot.as_slice()).ok());
        let access = own_snapshot
            .as_ref()
            .and_then(|s| s.island.private_data.as_ref());
        let white_flag =
            u32::from(!own && access.is_some_and(|p| p.white_list.contains(&req.user_id)));
        let black_flag =
            u32::from(!own && access.is_some_and(|p| p.black_list.contains(&req.user_id)));
        let snapshot = if own {
            own_snapshot
        } else {
            doc.local_peers
                .get(&req.user_id)
                .and_then(|peer| peer.island())
        }
        .unwrap_or_else(|| crate::island::snapshot::initial(req.user_id, ctx.gamedata));
        let public = snapshot.island.public_data;
        let private = snapshot.island.private_data.unwrap_or_default();
        let flag = |kind| {
            private
                .flag_list
                .iter()
                .find(|f| f.r#type == kind)
                .map_or(0, |f| f.flag)
        };
        let social = doc.island_card_social.as_ref();
        let other_card = social
            .and_then(|s| s.cards.get(&req.user_id))
            .filter(|_| !own);
        let (good_flag, label_flag) = other_card
            .map(|c| crate::island::card_social::marks(c, ctx.clock.unix_seconds(), &doc.region))
            .unwrap_or_default();
        Sc21327 {
            name: public.name,
            picture: if own {
                doc.island_card_picture.clone().unwrap_or_default()
            } else {
                String::new()
            },
            visit_word: if own {
                social.map(|s| s.word.clone()).unwrap_or_default()
            } else {
                String::new()
            },
            good_num: other_card.map_or(0, |c| c.likes),
            good_flag,
            label_flag,
            label_list: other_card
                .map(|c| {
                    c.labels
                        .iter()
                        .map(|(&id, &num)| PbIslandLabel { id, num })
                        .collect()
                })
                .unwrap_or_default(),
            lv: public.level,
            social_flag: flag(1),
            label_view_flag: flag(2),
            achieve_list: if own {
                social
                    .map(|s| {
                        s.groups
                            .iter()
                            .filter_map(|group| {
                                private
                                    .achievement_sys
                                    .finish_list
                                    .iter()
                                    .copied()
                                    .filter(|id| {
                                        ctx.gamedata
                                            .and_then(|g| g.island.achievements.get(id))
                                            .is_some_and(|a| a.group == *group)
                                    })
                                    .max_by_key(|id| {
                                        ctx.gamedata
                                            .and_then(|g| g.island.achievements.get(id))
                                            .map_or(0, |a| a.stage)
                                    })
                            })
                            .collect()
                    })
                    .unwrap_or_default()
            } else {
                vec![]
            },
            achieve_num: private.achievement_sys.finish_list.len() as u32,
            ship_num: public.ship_sys.ship_list.len() as u32,
            book_num: private.view_book.book_list.len() as u32,
            white_flag,
            black_flag,
            ..Default::default()
        }
    })
}

pub fn photo(ctx: &Ctx<'_>, commander: Commander, req: Cs21328) -> Option<Sc21329> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let snapshot = doc
            .island
            .as_ref()
            .and_then(|s| Sc21201::decode(s.snapshot.as_slice()).ok())
            .unwrap_or_else(|| crate::island::snapshot::initial(doc.commander_id, ctx.gamedata));
        let valid = match req.r#type {
            1 => req.picture.parse::<u32>().is_ok_and(|id| {
                id == DEFAULT_PHOTO
                    || snapshot.island.private_data.as_ref().is_some_and(|p| {
                        p.image_list
                            .iter()
                            .any(|image| image.id == id && image.num > 0)
                    })
            }),
            2 => !req.picture.is_empty(),
            _ => false,
        };
        if !valid || req.picture.len() > MAX_PICTURE_BYTES {
            return Err(());
        }
        doc.island_card_picture = Some(req.picture);
        Ok(())
    })?;
    Some(Sc21329 {
        result: u32::from(result.is_err()),
    })
}
