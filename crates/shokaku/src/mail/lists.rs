use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto,
};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const MAX_MAILS: usize = 5000;
const MAX_MAIL_BYTES: usize = 65536;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mailbox {
    pub inbox: BTreeMap<u32, Vec<u8>>,
    pub archive: BTreeMap<u32, Vec<u8>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) used_letter_groups: BTreeMap<u32, BTreeMap<u32, usize>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) received_letter_groups: BTreeMap<u32, BTreeMap<u32, usize>>,
}

impl Mailbox {
    pub(crate) fn send_item(
        &mut self,
        now: u32,
        item_id: u32,
        item_name: &str,
        count: u32,
    ) -> Option<proto::Sc30001> {
        self.send(
            now,
            format!("GM: {item_name}"),
            format!("{item_name} ×{count}"),
            vec![proto::Dropinfo {
                r#type: 2,
                id: item_id,
                number: count,
            }],
        )
    }

    pub(crate) fn send_rewards(
        &mut self,
        now: u32,
        title: &str,
        rewards: Vec<proto::Dropinfo>,
    ) -> Option<proto::Sc30001> {
        self.send(now, title.to_owned(), title.to_owned(), rewards)
    }

    fn send(
        &mut self,
        now: u32,
        title: String,
        content: String,
        attachment_list: Vec<proto::Dropinfo>,
    ) -> Option<proto::Sc30001> {
        let id = self.next_id(now)?;
        let mail = proto::MailInfo {
            id,
            date: now,
            title,
            content,
            attachment_list,
            read_flag: 1,
            attach_flag: 0,
            imp_flag: 0,
        };
        self.inbox.insert(id, mail.encode_to_vec());
        Some(self.counts())
    }

    pub(super) fn next_id(&self, now: u32) -> Option<u32> {
        if self.inbox.len() + self.archive.len() >= MAX_MAILS {
            return None;
        }
        Some(
            self.inbox
                .keys()
                .next_back()
                .max(self.archive.keys().next_back())
                .copied()
                .unwrap_or(0)
                .checked_add(1)?
                .max(now),
        )
    }

    pub fn valid(&self) -> bool {
        self.inbox.len() + self.archive.len() <= MAX_MAILS
            && self
                .received_letter_groups
                .values()
                .flat_map(|groups| groups.values())
                .try_fold(0usize, |total, count| total.checked_add(*count))
                .is_some_and(|total| total <= MAX_MAILS)
            && self.inbox.iter().all(|(id, bytes)| {
                *id != 0
                    && !self.archive.contains_key(id)
                    && bytes.len() <= MAX_MAIL_BYTES
                    && crate::wire::has_fields(
                        bytes,
                        <proto::MailInfo as crate::packet::Required>::REQUIRED,
                    )
                    && valid_attachments(bytes)
                    && proto::MailInfo::decode(bytes.as_slice()).is_ok_and(|mail| {
                        mail.id == *id
                            && (1..=2).contains(&mail.read_flag)
                            && mail.attach_flag <= 2
                            && mail.imp_flag <= 1
                    })
            })
            && self.archive.iter().all(|(id, bytes)| {
                *id != 0
                    && bytes.len() <= MAX_MAIL_BYTES
                    && crate::wire::has_fields(
                        bytes,
                        <proto::MailSimpleInfo as crate::packet::Required>::REQUIRED,
                    )
                    && valid_attachments(bytes)
                    && proto::MailSimpleInfo::decode(bytes.as_slice())
                        .is_ok_and(|mail| mail.id == *id)
            })
    }
    pub fn counts(&self) -> proto::Sc30001 {
        proto::Sc30001 {
            total_number: self.inbox.len() as u32,
            unread_number: self
                .inbox
                .values()
                .filter(|bytes| {
                    proto::MailInfo::decode(bytes.as_slice()).is_ok_and(|m| m.read_flag == 1)
                })
                .count() as u32,
        }
    }
}

fn valid_attachments(bytes: &[u8]) -> bool {
    crate::wire::WireMessage::parse(bytes).is_some_and(|wire| {
        wire.repeated(5).all(|value| {
            value.as_bytes().is_some_and(|data| {
                crate::wire::has_fields(
                    data,
                    <proto::Dropinfo as crate::packet::Required>::REQUIRED,
                ) && proto::Dropinfo::decode(data)
                    .is_ok_and(|drop| drop.r#type != 0 && drop.id != 0 && drop.number != 0)
            })
        })
    })
}

pub struct Inbox;
impl Packet for Inbox {
    const REQUEST: u16 = 30002;
    const RESPONSE: u16 = 30003;
    type Request = proto::Cs30002;
    type Response = proto::Sc30003;
}
pub struct Archive;
impl Packet for Archive {
    const REQUEST: u16 = 30004;
    const RESPONSE: u16 = 30005;
    type Request = proto::Cs30004;
    type Response = proto::Sc30005;
}
pub struct Titles;
impl Packet for Titles {
    const REQUEST: u16 = 30014;
    const RESPONSE: u16 = 30015;
    type Request = proto::Cs30014;
    type Response = proto::Sc30015;
}

fn range<T>(items: impl Iterator<Item = T>, begin: u32, end: u32) -> Vec<T> {
    if begin == 0 || end < begin {
        return Vec::new();
    }
    items
        .skip((begin - 1) as usize)
        .take((end - begin) as usize + 1)
        .collect()
}

pub fn inbox(ctx: &Ctx<'_>, commander: Commander, req: proto::Cs30002) -> Option<proto::Sc30003> {
    if !(1..=3).contains(&req.r#type)
        || (req.r#type == 1 && (req.index_begin == 0 || req.index_end < req.index_begin))
    {
        return None;
    }
    ctx.player_state?.read(Some(commander.0), |doc| {
        let mails = doc
            .mailbox
            .as_ref()
            .into_iter()
            .flat_map(|m| m.inbox.values())
            .filter_map(|bytes| {
                let mut mail = proto::MailInfo::decode(bytes.as_slice()).ok()?;
                mail.attach_flag = match (mail.attachment_list.is_empty(), mail.attach_flag) {
                    (true, _) => 0,
                    (false, 0) => 1,
                    (false, _) => 2,
                };
                Some(mail)
            });
        let mail_list = match req.r#type {
            1 => range(mails, req.index_begin, req.index_end),
            2 => mails.filter(|m| m.imp_flag == 1).collect(),
            3 => mails
                .filter(|m| {
                    m.attachment_list.iter().any(|a| {
                        !((a.r#type == 1 && (1..=3).contains(&a.id))
                            || (a.r#type == 2 && a.id == 20001))
                    })
                })
                .collect(),
            _ => unreachable!(),
        };
        proto::Sc30003 { mail_list }
    })
}
pub fn archive(ctx: &Ctx<'_>, commander: Commander, req: proto::Cs30004) -> Option<proto::Sc30005> {
    if req.index_begin == 0 || req.index_end < req.index_begin {
        return None;
    }
    ctx.player_state?.read(Some(commander.0), |doc| {
        let mails = doc
            .mailbox
            .as_ref()
            .into_iter()
            .flat_map(|m| m.archive.values())
            .filter_map(|bytes| proto::MailSimpleInfo::decode(bytes.as_slice()).ok());
        proto::Sc30005 {
            mail_list: range(mails, req.index_begin, req.index_end),
        }
    })
}

pub fn titles(ctx: &Ctx<'_>, commander: Commander, req: proto::Cs30014) -> Option<proto::Sc30015> {
    if req.id_list.len() > MAX_MAILS
        || req.id_list.contains(&0)
        || req
            .id_list
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>()
            .len()
            != req.id_list.len()
    {
        return None;
    }
    ctx.player_state?.read(Some(commander.0), |doc| {
        let mail_title_list = titles_from_mailbox(doc.mailbox.as_ref(), &req.id_list);
        proto::Sc30015 { mail_title_list }
    })
}

fn titles_from_mailbox(mailbox: Option<&Mailbox>, ids: &[u32]) -> Vec<proto::MailTitle> {
    ids.iter()
        .filter_map(|id| {
            let bytes = mailbox
                .and_then(|mailbox| mailbox.inbox.get(id))
                .or_else(|| mailbox.and_then(|mailbox| mailbox.archive.get(id)))?;
            let title = proto::MailInfo::decode(bytes.as_slice())
                .map(|mail| mail.title)
                .or_else(|_| proto::MailSimpleInfo::decode(bytes.as_slice()).map(|mail| mail.title))
                .ok()?;
            Some(proto::MailTitle { id: *id, title })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mail_titles_follow_requested_ids_across_inbox_and_archive() {
        let inbox = proto::MailInfo {
            id: 4,
            title: "inbox title".into(),
            ..Default::default()
        };
        let archive = proto::MailSimpleInfo {
            id: 9,
            title: "archive title".into(),
            ..Default::default()
        };
        let mut mailbox = Mailbox::default();
        mailbox.inbox.insert(4, inbox.encode_to_vec());
        mailbox.archive.insert(9, archive.encode_to_vec());

        assert_eq!(
            titles_from_mailbox(Some(&mailbox), &[9, 4, 99]),
            vec![
                proto::MailTitle {
                    id: 9,
                    title: "archive title".into(),
                },
                proto::MailTitle {
                    id: 4,
                    title: "inbox title".into(),
                },
            ]
        );
    }

    #[test]
    fn mailbox_counts_and_validation_follow_inbox_state() {
        let mail = proto::MailInfo {
            id: 4,
            read_flag: 1,
            attach_flag: 0,
            ..Default::default()
        };
        let mut state = Mailbox::default();
        state.inbox.insert(4, mail.encode_to_vec());
        assert!(state.valid());
        assert_eq!(
            state.counts(),
            proto::Sc30001 {
                unread_number: 1,
                total_number: 1
            }
        );
        state.inbox.insert(5, mail.encode_to_vec());
        assert!(!state.valid());
    }
}
