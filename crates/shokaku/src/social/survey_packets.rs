use crate::player::gamedata::value_entries_from;
use crate::{network::router::Reply, packet::Packet, proto::*};
use prost::Message;

fn survey_result(done: bool) -> u32 {
    u32::from(done)
}

fn mark_done(surveys: &mut std::collections::BTreeSet<u32>, survey_id: u32) -> bool {
    surveys.insert(survey_id)
}

pub struct Survey;

impl Packet for Survey {
    const REQUEST: u16 = 11025;
    const RESPONSE: u16 = 11026;
    type Request = Cs11025;
    type Response = Sc11026;
}

pub struct SurveyState;

impl Packet for SurveyState {
    const REQUEST: u16 = 11027;
    const RESPONSE: u16 = 11028;
    type Request = Cs11027;
    type Response = Sc11028;
}

pub struct MainSceneTracking;

impl Packet for MainSceneTracking {
    const REQUEST: u16 = 11029;
    const RESPONSE: u16 = 0;
    type Request = Cs11029;
    type Response = Sc11028;
}

pub struct GmCommand;

impl Packet for GmCommand {
    const REQUEST: u16 = 11100;
    const RESPONSE: u16 = 11101;
    type Request = Cs11100;
    type Response = Sc11101;
}

fn survey_matches(config: &serde_json::Value, survey_id: u32, level: u32) -> bool {
    let values = config
        .get("config_data")
        .and_then(|v| value_entries_from(v.clone()).ok())
        .unwrap_or_default();
    config.get("type").and_then(|v| v.as_u64()) == Some(101)
        && config.get("config_id").and_then(|v| v.as_u64()) == Some(u64::from(survey_id))
        && values.len() == 2
        && values[0].as_u64() == Some(1)
        && values[1]
            .as_u64()
            .is_some_and(|minimum| u64::from(level) >= minimum)
}

fn complete_survey(
    doc: &mut crate::player::document::PlayerDocument,
    survey_id: u32,
    title: &str,
    attachments: &[Dropinfo],
    now: u32,
) -> Result<bool, ()> {
    if doc.surveys_done.contains(&survey_id) {
        return Ok::<_, ()>(false);
    }
    if !title.is_empty() && !attachments.is_empty() {
        let mailbox = doc.mailbox.get_or_insert_with(Default::default);
        let id = mailbox
            .inbox
            .keys()
            .chain(mailbox.archive.keys())
            .copied()
            .max()
            .unwrap_or(0)
            .checked_add(1)
            .ok_or(())?;
        let mail = MailInfo {
            id,
            date: now,
            title: title.to_owned(),
            content: String::new(),
            attachment_list: attachments.to_vec(),
            attach_flag: 0,
            read_flag: 1,
            imp_flag: 0,
        };
        mailbox.inbox.insert(id, mail.encode_to_vec());
        if !mailbox.valid() {
            return Err(());
        }
    }
    mark_done(&mut doc.surveys_done, survey_id);
    Ok(true)
}

pub fn survey(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: Cs11025,
) -> Option<Reply<Sc11026>> {
    let survey_id = request.survey_id;
    let (Some(data), Some(snapshot)) = (ctx.gamedata, ctx.snapshot) else {
        return Some(Reply::from(Sc11026 { result: 1 }));
    };
    let player = Sc11003::decode(snapshot.payload(11003)?).ok()?;
    let activities = Sc11200::decode(snapshot.payload(11200)?).ok()?;
    let row = data.world_config("survey_data_template", survey_id);
    let open = activities.activity_list.iter().any(|activity| {
        (activity.stop_time == 0 || activity.stop_time > ctx.clock.unix_seconds())
            && data
                .activity_template(activity.id)
                .is_some_and(|config| survey_matches(config, survey_id, player.level))
    });
    let Some(row) = row.filter(|_| open) else {
        return Some(Reply::from(Sc11026 { result: 1 }));
    };
    let title = row
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_owned();
    let attachments = value_entries_from(row.get("bonus")?.clone())
        .ok()?
        .into_iter()
        .map(|value| {
            let fields = value_entries_from(value).ok()?;
            if fields.len() != 3 {
                return None;
            }
            Some(Dropinfo {
                r#type: fields[0].as_u64()?.try_into().ok()?,
                id: fields[1].as_u64()?.try_into().ok()?,
                number: fields[2].as_u64()?.try_into().ok()?,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    let state = ctx.player_state?;
    let (inserted, counts) = match state.write(Some(commander.0), |doc| {
        let inserted = complete_survey(
            doc,
            survey_id,
            &title,
            &attachments,
            ctx.clock.unix_seconds(),
        )?;
        let counts = if inserted && !title.is_empty() && !attachments.is_empty() {
            doc.mailbox.as_ref().map(|mailbox| mailbox.counts())
        } else {
            None
        };
        Ok::<_, ()>((inserted, counts))
    }) {
        Some(Ok(value)) => value,
        Some(Err(_)) | None => return Some(Reply::from(Sc11026 { result: 1 })),
    };
    let mut reply = Reply::from(Sc11026 { result: 0 });
    if let Some(counts) = counts {
        reply = reply.with_push(30001, &counts);
    }
    Some(if inserted {
        reply.with_push(11028, &Sc11028 { result: 1 })
    } else {
        reply
    })
}

pub fn survey_state(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: Cs11027,
) -> Option<Sc11028> {
    if request.survey_id == 0 {
        return Some(Sc11028 { result: 0 });
    }
    let done = ctx.player_state.and_then(|state| {
        state.read(Some(commander.0), |doc| {
            doc.surveys_done.contains(&request.survey_id)
        })
    });
    Some(Sc11028 {
        result: survey_result(done.unwrap_or(false)),
    })
}

pub fn tracking(
    _: &crate::network::router::Ctx<'_>,
    _: crate::network::router::Commander,
    _: Option<Cs11029>,
) {
}

pub fn gm_command(
    ctx: &crate::network::router::Ctx<'_>,
    _: crate::network::router::Commander,
    request: Cs11100,
) -> Option<Sc11101> {
    let now = ctx.clock.unix_seconds();
    if request.cmd == "time" || request.cmd == "nowtime" {
        return Some(Sc11101 {
            result: 0,
            msg: Some(format!("CMD:{} Result:ok {now}", request.cmd)),
        });
    }
    Some(Sc11101 {
        result: 1,
        msg: Some(format!("CMD:{} Result:unknown command", request.cmd)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn survey_responses_use_client_result_convention() {
        let not_done = Sc11028 { result: 0 };
        let done = Sc11028 { result: 1 };
        assert_eq!(not_done.result, 0);
        assert_eq!(done.result, 1);
        assert_eq!(Sc11026 { result: 0 }.result, 0);
    }

    #[test]
    fn survey_completion_is_persisted_once() {
        let mut surveys = std::collections::BTreeSet::new();
        assert!(mark_done(&mut surveys, 42));
        assert!(!mark_done(&mut surveys, 42));
        assert_eq!(survey_result(surveys.contains(&42)), 1);
        assert_eq!(survey_result(surveys.contains(&43)), 0);
    }

    #[test]
    fn survey_activity_requires_matching_id_and_level() {
        let config = serde_json::json!({"type": 101, "config_id": 1014, "config_data": [1, 10]});
        assert!(survey_matches(&config, 1014, 10));
        assert!(!survey_matches(&config, 1014, 9));
        assert!(!survey_matches(&config, 1015, 10));
    }

    #[test]
    fn survey_completion_creates_one_claimable_reward_mail() {
        let mut doc = crate::player::document::PlayerDocument::default();
        let drops = vec![Dropinfo {
            r#type: 2,
            id: 20001,
            number: 5,
        }];
        assert_eq!(
            complete_survey(&mut doc, 1014, "Survey", &drops, 123),
            Ok(true)
        );
        assert_eq!(
            complete_survey(&mut doc, 1014, "Survey", &drops, 123),
            Ok(false)
        );
        let mailbox = doc.mailbox.unwrap();
        assert!(mailbox.valid());
        assert_eq!(mailbox.inbox.len(), 1);
        let mail = MailInfo::decode(mailbox.inbox[&1].as_slice()).unwrap();
        assert_eq!(mail.attachment_list, drops);
        assert_eq!(mail.date, 123);
    }

    #[test]
    fn telemetry_packet_is_registered_as_one_way() {
        assert_eq!(MainSceneTracking::REQUEST, 11029);
        assert_eq!(MainSceneTracking::RESPONSE, 0);
    }
}
