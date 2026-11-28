use crate::network::router::{Commander, Ctx};
use crate::proto::*;
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const MAX_WORD_CHARS: usize = 60;
const MAX_CARDS: usize = 4096;
const LABEL_MAX: u32 = 12;
const DAY: u32 = 86_400;
const WEEK: u32 = 7 * DAY;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Social {
    pub word: String,
    #[serde(default)]
    pub groups: Vec<u32>,
    pub cards: BTreeMap<u32, CardState>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CardState {
    pub likes: u32,
    pub labels: BTreeMap<u32, u32>,
    pub like_reset: Option<u32>,
    pub label_reset: Option<u32>,
}

impl Social {
    pub fn valid(&self) -> bool {
        self.groups.len() <= 100
            && self.word.chars().count() <= MAX_WORD_CHARS
            && self.cards.len() <= MAX_CARDS
            && self.cards.iter().all(|(id, card)| {
                *id != 0
                    && card.labels.len() <= LABEL_MAX as usize
                    && card.labels.keys().all(|id| (1..=LABEL_MAX).contains(id))
            })
    }
}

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
packet!(Word, Cs21330, Sc21331, 21330);
packet!(Flags, Cs21332, Sc21333, 21332);
packet!(Like, Cs21334, Sc21335, 21334);
packet!(Label, Cs21336, Sc21337, 21336);

fn anchor(region: &str) -> u32 {
    match region {
        "EN" => 1_606_114_800,
        "CN" | "TW" => 1_606_060_800,
        _ => 1_606_057_200,
    }
}

pub fn boundary(now: u32, region: &str, period: u32) -> u32 {
    crate::island::config::next_boundary(now, anchor(region), period)
}

pub fn word(ctx: &Ctx<'_>, commander: Commander, req: Cs21330) -> Option<Sc21331> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        if req.visit_word.chars().count() > MAX_WORD_CHARS {
            return Err(());
        }
        doc.island_card_social
            .get_or_insert_with(Social::default)
            .word = req.visit_word;
        Ok(())
    })?;
    Some(Sc21331 {
        result: u32::from(result.is_err()),
    })
}

pub fn flags(ctx: &Ctx<'_>, commander: Commander, req: Cs21332) -> Option<Sc21333> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        if req
            .flag_list
            .iter()
            .any(|f| !(1..=2).contains(&f.r#type) || f.flag > 1)
        {
            return Err(());
        }
        let mut snapshot = match &doc.island {
            Some(saved) => Sc21201::decode(saved.snapshot.as_slice()).map_err(|_| ())?,
            None => crate::island::snapshot::initial(doc.commander_id, ctx.gamedata),
        };
        let list = &mut snapshot.island.private_data.as_mut().ok_or(())?.flag_list;
        for flag in req.flag_list {
            if let Some(existing) = list.iter_mut().find(|f| f.r#type == flag.r#type) {
                *existing = flag;
            } else {
                list.push(flag);
            }
        }
        doc.island = Some(crate::island::snapshot::IslandState {
            snapshot: snapshot.encode_to_vec(),
        });
        Ok(())
    })?;
    Some(Sc21333 {
        result: u32::from(result.is_err()),
    })
}

fn rate(ctx: &Ctx<'_>, commander: Commander, user_id: u32, label: Option<u32>) -> Option<bool> {
    let now = ctx.clock.unix_seconds();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        if user_id == 0
            || user_id == doc.commander_id
            || label.is_some_and(|id| !(1..=LABEL_MAX).contains(&id))
        {
            return Err(());
        }
        let reset = boundary(now, &doc.region, if label.is_some() { WEEK } else { DAY });
        let social = doc.island_card_social.get_or_insert_with(Social::default);
        if !social.cards.contains_key(&user_id) && social.cards.len() >= MAX_CARDS {
            return Err(());
        }
        let card = social.cards.entry(user_id).or_default();
        if let Some(id) = label {
            if card.label_reset == Some(reset) {
                return Err(());
            }
            card.label_reset = Some(reset);
            *card.labels.entry(id).or_default() += 1;
        } else {
            if card.like_reset == Some(reset) {
                return Err(());
            }
            card.like_reset = Some(reset);
            card.likes += 1;
        }
        Ok(())
    })?;
    Some(result.is_ok())
}

pub fn like(ctx: &Ctx<'_>, commander: Commander, req: Cs21334) -> Option<Sc21335> {
    Some(Sc21335 {
        result: u32::from(!rate(ctx, commander, req.user_id, None)?),
    })
}
pub fn label(ctx: &Ctx<'_>, commander: Commander, req: Cs21336) -> Option<Sc21337> {
    Some(Sc21337 {
        result: u32::from(!rate(ctx, commander, req.user_id, Some(req.label_id))?),
    })
}

pub fn marks(card: &CardState, now: u32, region: &str) -> (u32, u32) {
    (
        u32::from(card.like_reset == Some(boundary(now, region, DAY))),
        u32::from(card.label_reset == Some(boundary(now, region, WEEK))),
    )
}
