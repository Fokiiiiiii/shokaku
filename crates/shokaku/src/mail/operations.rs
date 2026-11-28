use crate::{
    inventory::ledger::{Drop, DropKind, Inventory},
    mail::lists::Mailbox,
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{Cs30006, Dropinfo, MailInfo, MailSimpleInfo, Sc30007},
};
use prost::Message;
use std::collections::BTreeSet;

const MAX_MATCHES: usize = 5000;

pub struct Deal;
impl Packet for Deal {
    const REQUEST: u16 = 30006;
    const RESPONSE: u16 = 30007;
    type Request = Cs30006;
    type Response = Sc30007;
}

fn valid_request(req: &Cs30006) -> bool {
    (1..=7).contains(&req.cmd)
        && req.match_list.len() <= 3
        && req.match_list.iter().all(|filter| {
            (1..=3).contains(&filter.r#type)
                && (filter.r#type != 1 || !filter.arg_list.is_empty())
                && filter.arg_list.len() <= MAX_MATCHES
                && !filter.arg_list.contains(&0)
                && filter
                    .arg_list
                    .iter()
                    .copied()
                    .collect::<BTreeSet<_>>()
                    .len()
                    == filter.arg_list.len()
        })
}

fn matches(mail: &MailInfo, filters: &[crate::proto::MatchExpression]) -> bool {
    filters.is_empty()
        || filters.iter().any(|filter| match filter.r#type {
            1 => filter.arg_list.contains(&mail.id),
            2 => mail
                .attachment_list
                .iter()
                .any(|drop| drop.r#type == 1 && filter.arg_list.contains(&drop.id)),
            3 => mail
                .attachment_list
                .iter()
                .any(|drop| drop.r#type == 2 && filter.arg_list.contains(&drop.id)),
            _ => false,
        })
}

fn drop_kind(kind: u32) -> Option<DropKind> {
    match kind {
        1 => Some(DropKind::Resource),
        2 => Some(DropKind::Item),
        _ => None,
    }
}

fn collect_drops(mails: &[MailInfo]) -> Option<Vec<Drop>> {
    let mut drops = Vec::new();
    for mail in mails {
        for attachment in &mail.attachment_list {
            drops.push(Drop {
                kind: drop_kind(attachment.r#type)?,
                id: attachment.id,
                count: u64::from(attachment.number),
            });
        }
    }
    Some(drops)
}

fn drop_infos(drops: &[Drop]) -> Option<Vec<Dropinfo>> {
    drops
        .iter()
        .map(|drop| {
            Some(Dropinfo {
                r#type: match drop.kind {
                    DropKind::Resource => 1,
                    DropKind::Item => 2,
                    DropKind::Unsupported(_) => return None,
                },
                id: drop.id,
                number: u32::try_from(drop.count).ok()?,
            })
        })
        .collect()
}

fn apply(
    mailbox: &mut Mailbox,
    req: &Cs30006,
    inventory: Option<(&Inventory, &mut crate::inventory::ledger::Ledger)>,
) -> Option<Sc30007> {
    if !valid_request(req) {
        return None;
    }
    let mut mails = mailbox
        .inbox
        .iter()
        .map(|(id, bytes)| Some((*id, MailInfo::decode(bytes.as_slice()).ok()?)))
        .collect::<Option<Vec<_>>>()?;
    mails.retain(|(_, mail)| matches(mail, &req.match_list));
    let eligible = mails
        .into_iter()
        .filter(|(_, mail)| match req.cmd {
            1 => mail.read_flag == 1,
            2 => mail.imp_flag == 0,
            3 => mail.imp_flag == 1,
            4 => mail.attachment_list.is_empty() || mail.attach_flag != 0,
            5 => mail.attach_flag == 0 && !mail.attachment_list.is_empty(),
            6 => mail.attach_flag == 0 && !mail.attachment_list.is_empty(),
            7 => mailbox.archive.len() < MAX_MATCHES,
            _ => false,
        })
        .collect::<Vec<_>>();
    let eligible_mails = eligible
        .iter()
        .map(|(_, mail)| mail.clone())
        .collect::<Vec<_>>();
    let drops = if matches!(req.cmd, 5 | 6) {
        collect_drops(&eligible_mails)?
    } else {
        Vec::new()
    };
    if req.cmd == 5 {
        let (base, ledger) = inventory?;
        *ledger = base.grant(ledger, &drops).ok()?;
    }
    let mut ids = Vec::new();
    if req.cmd != 6 {
        for (id, mut mail) in eligible {
            match req.cmd {
                1 => mail.read_flag = 2,
                2 => mail.imp_flag = 1,
                3 => mail.imp_flag = 0,
                4 => {
                    mailbox.inbox.remove(&id);
                    ids.push(id);
                    continue;
                }
                5 => {
                    mail.attach_flag = 1;
                    mail.read_flag = 2;
                }
                7 => {
                    let simple = MailSimpleInfo {
                        id: mail.id,
                        date: mail.date,
                        title: mail.title,
                        content: mail.content,
                        attachment_list: mail.attachment_list,
                    };
                    mailbox.inbox.remove(&id);
                    mailbox.archive.insert(id, simple.encode_to_vec());
                    ids.push(id);
                    continue;
                }
                _ => return None,
            }
            mailbox.inbox.insert(id, mail.encode_to_vec());
            ids.push(id);
        }
    } else {
        ids.extend(eligible.into_iter().map(|(id, _)| id));
    }
    let unread_number = mailbox
        .inbox
        .values()
        .filter(|bytes| MailInfo::decode(bytes.as_slice()).is_ok_and(|mail| mail.read_flag == 1))
        .count() as u32;
    Some(Sc30007 {
        result: 0,
        mail_id_list: ids,
        drop_list: drop_infos(&drops)?,
        unread_number,
    })
}

pub fn deal(ctx: &Ctx<'_>, commander: Commander, req: Cs30006) -> Option<Sc30007> {
    if !valid_request(&req) {
        return None;
    }
    let state = ctx.player_state?;
    let base = if req.cmd == 5 {
        let snapshot = ctx.snapshot?;
        Some(Inventory::from_login(
            snapshot.payload(11003)?,
            snapshot.payload(15001)?,
        )?)
    } else {
        None
    };
    let result = state.write(Some(commander.0), |doc| {
        let mut mailbox = doc.mailbox.clone().unwrap_or_default();
        let mut ledger = doc.inventory.clone().unwrap_or_default();
        let reply = apply(
            &mut mailbox,
            &req,
            base.as_ref().map(|base| (base, &mut ledger)),
        )
        .ok_or(())?;
        doc.mailbox = Some(mailbox);
        if req.cmd == 5 {
            doc.inventory = Some(ledger);
        }
        Ok(reply)
    });
    match result {
        Some(Ok(reply)) => Some(reply),
        Some(Err(crate::player::store::StoreError::Rejected(()))) => Some(Sc30007 {
            result: 1,
            mail_id_list: Vec::new(),
            drop_list: Vec::new(),
            unread_number: 0,
        }),
        Some(Err(crate::player::store::StoreError::Persist(_))) | None => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mailbox() -> Mailbox {
        let mail = MailInfo {
            id: 42,
            date: 100,
            title: "title".into(),
            content: "body".into(),
            attachment_list: vec![Dropinfo {
                r#type: 2,
                id: 200,
                number: 3,
            }],
            attach_flag: 0,
            read_flag: 1,
            imp_flag: 0,
        };
        Mailbox {
            inbox: [(42, mail.encode_to_vec())].into_iter().collect(),
            archive: Default::default(),
        }
    }

    fn request(cmd: u32) -> Cs30006 {
        Cs30006 {
            cmd,
            match_list: Vec::new(),
        }
    }

    #[test]
    fn read_operation_updates_persisted_mail_and_unread_count() {
        let mut mailbox = mailbox();
        let reply = apply(&mut mailbox, &request(1), None).unwrap();
        assert_eq!(reply.mail_id_list, vec![42]);
        assert_eq!(reply.unread_number, 0);
        assert_eq!(
            MailInfo::decode(mailbox.inbox[&42].as_slice())
                .unwrap()
                .read_flag,
            2
        );
    }

    #[test]
    fn attachment_operation_grants_items_and_marks_mail_read_and_claimed() {
        let mut mailbox = mailbox();
        let inventory = Inventory::default();
        let mut ledger = crate::inventory::ledger::Ledger::default();
        let reply = apply(&mut mailbox, &request(5), Some((&inventory, &mut ledger))).unwrap();
        assert_eq!(reply.mail_id_list, vec![42]);
        assert_eq!(reply.drop_list[0].number, 3);
        assert_eq!(inventory.effective(&ledger).balance(DropKind::Item, 200), 3);
        let mail = MailInfo::decode(mailbox.inbox[&42].as_slice()).unwrap();
        assert_eq!(mail.attach_flag, 1);
        assert_eq!(mail.read_flag, 2);
    }

    #[test]
    fn move_operation_archives_selected_mail() {
        let mut mailbox = mailbox();
        let reply = apply(&mut mailbox, &request(7), None).unwrap();
        assert_eq!(reply.mail_id_list, vec![42]);
        assert!(!mailbox.inbox.contains_key(&42));
        assert_eq!(
            MailSimpleInfo::decode(mailbox.archive[&42].as_slice())
                .unwrap()
                .title,
            "title"
        );
    }

    #[test]
    fn drop_filters_allow_one_empty_category_without_matching_every_mail() {
        let mut request = request(5);
        request.match_list = vec![
            crate::proto::MatchExpression {
                r#type: 2,
                arg_list: Vec::new(),
            },
            crate::proto::MatchExpression {
                r#type: 3,
                arg_list: vec![999],
            },
        ];
        assert!(valid_request(&request));
        let mut mailbox = mailbox();
        let inventory = Inventory::default();
        let mut ledger = crate::inventory::ledger::Ledger::default();
        let reply = apply(&mut mailbox, &request, Some((&inventory, &mut ledger))).unwrap();
        assert!(reply.mail_id_list.is_empty());
        assert_eq!(reply.drop_list, Vec::<Dropinfo>::new());
    }
}
