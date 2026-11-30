use super::Projection;
use prost::Message;
use shokaku_core::wire::WireMessage;

impl Projection<'_> {
    pub(super) fn friends(&self, mut payload: Vec<u8>) -> Option<Vec<u8>> {
        let doc = self.doc;
        let snapshot = self.snapshot;
        let gm_enabled = self.gm_enabled;
        if let Some(state) = &doc.friend_social {
            payload = crate::social::friend_social::project(&payload, state)?;
        }
        if gm_enabled {
            payload = crate::gm::friend::project(&payload, snapshot.region())?;
        }
        Some(payload)
    }

    pub(super) fn meowfficers(&self, mut payload: Vec<u8>) -> Option<Vec<u8>> {
        let doc = self.doc;
        let now = self.now;
        if let Some(state) = &doc.meowfficer {
            let message = crate::proto::Sc25001 {
                commanders: state
                    .commanders
                    .iter()
                    .map(|(id, cat)| crate::meowfficer::overview::commander_info(*id, cat))
                    .collect(),
                r#box: state
                    .boxes
                    .iter()
                    .map(crate::meowfficer::overview::box_info)
                    .collect(),
                usage_count: state.usage_count,
                presets: state
                    .presets
                    .iter()
                    .map(crate::meowfficer::overview::preset_info)
                    .collect(),
            };
            payload = prost::Message::encode_to_vec(&message);
        }
        if let Some(economy) = &doc.meowfficer_economy {
            let mut message = WireMessage::parse(&payload)?;
            message.set_varint(
                3,
                u64::from(crate::meowfficer::economy::usage(
                    &economy.purchase,
                    now,
                    &doc.region,
                )),
            );
            payload = message.encode();
        }
        Some(payload)
    }

    pub(super) fn game_room(&self, mut payload: Vec<u8>) -> Option<Vec<u8>> {
        let doc = self.doc;
        let now = self.now;
        if let Some(push) = &doc.game_room_push {
            if !crate::wire::has_fields(
                push,
                <crate::proto::Sc26120 as crate::packet::Required>::REQUIRED,
            ) {
                return None;
            }
            let mut state = crate::proto::Sc26120::decode(push.as_slice()).ok()?;
            if doc.game_room_month.is_some_and(|month| {
                month != crate::minigame::game_room_settlement::month(now, &doc.region)
            }) {
                state.monthly_ticket = 0;
            }
            crate::minigame::game_room_coin::refresh(
                &mut state,
                doc.game_room_coin_week,
                now,
                &doc.region,
            );
            payload = state.encode_to_vec();
        }
        Some(payload)
    }

    pub(super) fn backyard(&self, mut payload: Vec<u8>) -> Option<Vec<u8>> {
        let doc = self.doc;
        let data = self.data;
        if let Some(backyard) = &doc.backyard {
            payload = crate::backyard::ops::project_snapshot(&backyard.snapshot)?;
        }
        if let Some(data) = data {
            let mut dorm = crate::proto::Sc19001::decode(payload.as_slice()).ok()?;
            crate::backyard::ops::add_starter_furniture(&mut dorm, data);
            payload = dorm.encode_to_vec();
        }
        Some(payload)
    }

    pub(super) fn dorm3d(&self, payload: Vec<u8>) -> Option<Vec<u8>> {
        let doc = self.doc;
        let now = self.now;
        let snapshot = self.snapshot;
        let payload = crate::dorm3d::overview::project(
            &payload,
            doc.dorm3d.as_ref().unwrap_or(&Default::default()),
            now,
            snapshot.region,
        )?;
        Some(payload)
    }

    pub(super) fn mail_count(&self, mut payload: Vec<u8>) -> Option<Vec<u8>> {
        let doc = self.doc;
        if let Some(mailbox) = &doc.mailbox {
            payload = mailbox.counts().encode_to_vec();
        }
        Some(payload)
    }

    pub(super) fn compensation(&self, mut payload: Vec<u8>) -> Option<Vec<u8>> {
        let doc = self.doc;
        let now = self.now;
        if let Some(state) = &doc.compensation {
            payload = crate::mail::compensation::login_notification(state, now)?.encode_to_vec();
        }
        Some(payload)
    }
}
