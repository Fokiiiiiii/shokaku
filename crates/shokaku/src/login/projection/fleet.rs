use super::Projection;
use prost::Message;

impl Projection<'_> {
    pub(super) fn academy(&self, mut payload: Vec<u8>) -> Option<Vec<u8>> {
        let doc = self.doc;
        let now = self.now;
        if let Some(&n) = doc.capacities.get(&9) {
            let mut m = crate::wire::WireMessage::parse(&payload)?;
            m.set_varint(9, n.into());
            payload = m.encode();
        }
        if let Some(academy) = &doc.skill_academy {
            let mut packet = crate::proto::Sc22001::decode(payload.as_slice()).ok()?;
            packet.skill_class_list = academy
                .lessons
                .iter()
                .map(|(&room_id, lesson)| crate::proto::SkillClass {
                    room_id,
                    ship_id: lesson.ship_id,
                    start_time: lesson.start_time,
                    finish_time: lesson.finish_time,
                    skill_pos: lesson.skill_id,
                    exp: lesson.exp,
                })
                .collect();
            let region = crate::login::Region::parse(&doc.region)?;
            let day = crate::fleet::skill_academy::server_day(now, region);
            packet.daily_finish_buff_cnt = if academy.quick_finish_day == day {
                academy.quick_finishes
            } else {
                0
            };
            payload = packet.encode_to_vec();
        }
        if let Some(academy) = &doc.academy {
            payload =
                crate::fleet::naval_academy::project_academy(&payload, academy, &doc.region, now)?;
        }
        Some(payload)
    }

    pub(super) fn handbook(&self, mut payload: Vec<u8>) -> Option<Vec<u8>> {
        let doc = self.doc;
        let data = self.data;
        if doc.commander_manual.is_some() {
            payload = crate::player::commander_manual::project(&payload, doc)?;
        }
        if doc.handbook.is_some() || data.is_some() {
            payload = crate::fleet::tactical_lessons::project_handbooks_with_data(
                &payload,
                doc.handbook.as_ref(),
                data,
            )?;
        }
        Some(payload)
    }

    pub(super) fn technology_research(&self, mut payload: Vec<u8>) -> Option<Vec<u8>> {
        let doc = self.doc;
        let snapshot = self.snapshot;
        let now = self.now;
        if let Some(research) = &doc.technology_research {
            let mut state = crate::proto::Sc63000::decode(payload.as_slice()).ok()?;
            state.queue = crate::fleet::technology_queue_blueprint::queue_projection(research);
            if research.catchup_selected || research.catchup_version != 0 {
                let mut research = research.clone();
                crate::fleet::technology_research::seed_catchup(&mut research, Some(snapshot));
                state.catchup =
                    crate::fleet::technology_queue_blueprint::catchup_projection(&research);
            }
            crate::fleet::technology_research::project_research(&mut state, research, now);
            payload = state.encode_to_vec();
        }
        Some(payload)
    }

    pub(super) fn fleet_technology(&self, mut payload: Vec<u8>) -> Option<Vec<u8>> {
        let doc = self.doc;
        if doc.fleet_technology.is_some() || doc.fleet_technology_attr_additions.is_some() {
            let mut state = crate::proto::Sc64000::decode(payload.as_slice()).ok()?;
            if let Some(technology) = &doc.fleet_technology {
                state.tech_list = technology.projection();
            }
            if let Some(values) = &doc.fleet_technology_attr_additions {
                state.techset_list = values
                    .iter()
                    .map(|value| crate::proto::Techset {
                        ship_type: value.ship_type,
                        attr_type: value.attr_type,
                        set_value: value.set_value,
                    })
                    .collect();
            }
            payload = state.encode_to_vec();
        }
        Some(payload)
    }

    pub(super) fn blueprints(&self, mut payload: Vec<u8>) -> Option<Vec<u8>> {
        let doc = self.doc;
        let now = self.now;
        if let Some(research) = &doc.technology_research {
            let mut state = crate::proto::Sc63100::decode(payload.as_slice()).ok()?;
            crate::fleet::technology_queue_blueprint::project_blueprints(
                &mut state,
                research,
                &doc.ship_rows,
            );
            state.cold_time = research.blueprint_cold_time;
            let day = now.saturating_add(8 * 60 * 60) / 86_400;
            if research.blueprint_pursued_day == day {
                state.daily_catchup_strengthen = research.blueprint_pursued_count;
                state.daily_catchup_strengthen_ur = research.blueprint_pursued_ur_count;
            } else {
                state.daily_catchup_strengthen = 0;
                state.daily_catchup_strengthen_ur = 0;
            }
            payload = state.encode_to_vec();
        }
        Some(payload)
    }

    pub(super) fn formation(&self, mut payload: Vec<u8>) -> Option<Vec<u8>> {
        let doc = self.doc;
        if let Some(groups) = &doc.fleet_groups {
            payload = crate::fleet::formation::snapshot_payload(&payload, groups)?;
        }
        Some(payload)
    }
}
