use crate::{
    inventory::ledger::{Drop, DropKind, Inventory, Ledger},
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
            if attachment.r#type == 19 {
                continue;
            }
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

#[derive(Clone, Copy)]
struct ResourceCaps {
    regular: [u64; 2],
    storage: [u64; 2],
}

fn split_resources(
    base: &Inventory,
    ledger: &Ledger,
    drops: Vec<Drop>,
    caps: ResourceCaps,
) -> Vec<Drop> {
    let effective = base.effective(ledger);
    let mut room = caps.regular;
    let mut storage = caps.storage;
    for i in 0..2 {
        room[i] = room[i].saturating_sub(effective.balance(DropKind::Resource, i as u32 + 1));
        storage[i] =
            storage[i].saturating_sub(effective.balance(DropKind::Resource, i as u32 + 16));
    }
    let mut result = Vec::new();
    for mut drop in drops {
        if drop.kind == DropKind::Resource && (1..=2).contains(&drop.id) {
            let remaining = &mut room[(drop.id - 1) as usize];
            let regular = drop.count.min(*remaining);
            *remaining -= regular;
            if regular > 0 {
                result.push(Drop {
                    count: regular,
                    ..drop.clone()
                });
            }
            drop.count -= regular;
            drop.id += 15;
        }
        if drop.kind == DropKind::Resource && (16..=17).contains(&drop.id) {
            let remaining = &mut storage[(drop.id - 16) as usize];
            drop.count = drop.count.min(*remaining);
            *remaining -= drop.count;
        }
        if drop.count > 0 {
            result.push(drop);
        }
    }
    result
}

fn apply(
    mailbox: &mut Mailbox,
    req: &Cs30006,
    mut inventory: Option<(&Inventory, &mut Ledger, ResourceCaps)>,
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
        .filter(|(_, mail)| mail.attach_flag == 0)
        .map(|(_, mail)| mail.clone())
        .collect::<Vec<_>>();
    let mut drops = if matches!(req.cmd, 5..=7) {
        collect_drops(&eligible_mails)?
    } else {
        Vec::new()
    };
    if matches!(req.cmd, 5 | 7) && !drops.is_empty() {
        let (base, ledger, caps) = inventory.as_mut()?;
        drops = split_resources(base, ledger, drops, *caps);
        **ledger = base.grant(ledger, &drops).ok()?;
    }
    let letters: Vec<_> = if matches!(req.cmd, 5..=7) {
        eligible_mails
            .iter()
            .flat_map(|mail| &mail.attachment_list)
            .filter(|drop| drop.r#type == 19)
            .cloned()
            .collect()
    } else {
        Vec::new()
    };
    if matches!(req.cmd, 5 | 7) && !letters.is_empty() {
        let (base, ledger, _) = inventory?;
        let items: Vec<_> = letters
            .iter()
            .map(|drop| Drop {
                kind: DropKind::Item,
                id: drop.id,
                count: 1,
            })
            .collect();
        *ledger = base.grant(ledger, &items).ok()?;
        for drop in &letters {
            let count = mailbox
                .received_letter_groups
                .entry(drop.id)
                .or_default()
                .entry(drop.number)
                .or_default();
            *count = count.checked_add(1)?;
        }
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
        drop_list: drop_infos(&drops)?.into_iter().chain(letters).collect(),
        unread_number,
    })
}

pub fn deal(ctx: &Ctx<'_>, commander: Commander, req: Cs30006) -> Option<Sc30007> {
    if !valid_request(&req) {
        return None;
    }
    let state = ctx.player_state?;
    let base = if matches!(req.cmd, 5 | 7) {
        let snapshot = ctx.snapshot?;
        Some(Inventory::from_login(
            snapshot.payload(11003)?,
            snapshot.payload(15001)?,
        )?)
    } else {
        None
    };
    let cap = |name| {
        ctx.gamedata
            .and_then(|data| data.gameset(name))
            .and_then(|entry| u64::try_from(entry.key_value).ok())
            .unwrap_or(u64::from(u32::MAX))
    };
    let result = state.write(Some(commander.0), |doc| {
        let mut mailbox = doc.mailbox.clone().unwrap_or_default();
        let mut ledger = doc.inventory.clone().unwrap_or_default();
        let inventory = base.as_ref().map(|base| {
            let storage_level = doc.mail_storage_level.or_else(|| {
                let player = ctx.snapshot?.payload(11003)?;
                Some(
                    crate::proto::Sc11003::decode(player)
                        .ok()?
                        .mail_storeroom_lv,
                )
            });
            let row = ctx
                .gamedata
                .and_then(|data| data.world_config("mail_storeroom", storage_level?));
            let storage = ["gold_store", "oil_store"].map(|key| {
                row.and_then(|row| row.get(key))
                    .and_then(serde_json::Value::as_u64)
                    .unwrap_or(u64::from(u32::MAX))
            });
            let caps = ResourceCaps {
                regular: [cap("max_gold"), cap("max_oil")],
                storage,
            };
            (base, &mut ledger, caps)
        });
        let reply = apply(&mut mailbox, &req, inventory).ok_or(())?;
        doc.mailbox = Some(mailbox);
        if matches!(req.cmd, 5 | 7) {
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
            ..Default::default()
        }
    }

    fn caps(regular: [u64; 2], storage: [u64; 2]) -> ResourceCaps {
        ResourceCaps { regular, storage }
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
        let reply = apply(
            &mut mailbox,
            &request(5),
            Some((&inventory, &mut ledger, caps([100; 2], [100; 2]))),
        )
        .unwrap();
        assert_eq!(reply.mail_id_list, vec![42]);
        assert_eq!(reply.drop_list[0].number, 3);
        assert_eq!(inventory.effective(&ledger).balance(DropKind::Item, 200), 3);
        let mail = MailInfo::decode(mailbox.inbox[&42].as_slice()).unwrap();
        assert_eq!(mail.attach_flag, 1);
        assert_eq!(mail.read_flag, 2);
    }

    #[test]
    fn move_operation_grants_attachments_once_and_archives_selected_mail() {
        let mut mailbox = mailbox();
        let inventory = Inventory::default();
        let mut ledger = Ledger::default();
        assert!(apply(&mut mailbox, &request(7), None).is_none());
        assert!(mailbox.inbox.contains_key(&42));
        let reply = apply(
            &mut mailbox,
            &request(7),
            Some((&inventory, &mut ledger, caps([100; 2], [100; 2]))),
        )
        .unwrap();
        assert_eq!(reply.drop_list[0].number, 3);
        assert_eq!(inventory.effective(&ledger).balance(DropKind::Item, 200), 3);
        assert!(
            apply(&mut mailbox, &request(7), None)
                .unwrap()
                .drop_list
                .is_empty()
        );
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
    fn resource_attachments_fill_regular_balance_then_stop_at_storage_limit() {
        for cmd in [5, 7] {
            let mut mailbox = mailbox();
            let mut mail = MailInfo::decode(mailbox.inbox[&42].as_slice()).unwrap();
            mail.attachment_list = [3, 4]
                .map(|number| Dropinfo {
                    r#type: 1,
                    id: 1,
                    number,
                })
                .to_vec();
            mailbox.inbox.insert(42, mail.encode_to_vec());
            let inventory = Inventory::default();
            let mut ledger = inventory
                .grant(
                    &Ledger::default(),
                    &[Drop {
                        kind: DropKind::Resource,
                        id: 16,
                        count: 9,
                    }],
                )
                .unwrap();
            let reply = apply(
                &mut mailbox,
                &request(cmd),
                Some((&inventory, &mut ledger, caps([5, 10], [10, 20]))),
            )
            .unwrap();
            assert_eq!(
                reply
                    .drop_list
                    .iter()
                    .map(|d| (d.id, d.number))
                    .collect::<Vec<_>>(),
                [(1, 3), (1, 2), (16, 1)]
            );
            let effective = inventory.effective(&ledger);
            assert_eq!(effective.balance(DropKind::Resource, 1), 5);
            assert_eq!(effective.balance(DropKind::Resource, 16), 10);
        }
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
        let reply = apply(
            &mut mailbox,
            &request,
            Some((&inventory, &mut ledger, caps([100; 2], [100; 2]))),
        )
        .unwrap();
        assert!(reply.mail_id_list.is_empty());
        assert_eq!(reply.drop_list, Vec::<Dropinfo>::new());
    }
}
