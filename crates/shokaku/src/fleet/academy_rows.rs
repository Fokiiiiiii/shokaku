use crate::{
    player::document::PlayerDocument,
    proto::{NavalacademyClass, Sc22001, SkillClass},
};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Serialize, Deserialize)]
pub struct AcademyRows {
    facilities: BTreeMap<u32, (u32, u32)>,
    proficiency: Option<u32>,
    quick: Option<u32>,
    lessons: Vec<(u32, Vec<u8>)>,
}

impl PlayerDocument {
    pub(crate) fn import_academy(&mut self, bytes: &[u8]) -> Option<()> {
        let p = Sc22001::decode(bytes).ok()?;
        if p.encode_to_vec() != bytes {
            return None;
        }
        self.capacities.entry(9).or_insert(p.skill_class_num);
        self.academy_rows = Some(AcademyRows {
            facilities: [
                (1, (p.oil_well_level, p.oil_well_lv_up_time)),
                (3, (p.gold_well_level, p.gold_well_lv_up_time)),
                (5, (p.class_lv, p.class_lv_up_time)),
            ]
            .into(),
            proficiency: Some(p.class.proficiency),
            quick: Some(p.daily_finish_buff_cnt),
            lessons: p
                .skill_class_list
                .into_iter()
                .map(|l| (l.room_id, l.encode_to_vec()))
                .collect(),
        });
        self.take_academy_fields();
        Some(())
    }
    pub(crate) fn take_academy_fields(&mut self) {
        let Some(rows) = &mut self.academy_rows else {
            return;
        };
        if let Some(shop) = &self.normal_shop {
            rows.facilities
                .retain(|tag, _| !shop.facilities.contains_key(tag));
        }
        if self.skill_academy.is_some() {
            rows.lessons.clear();
            rows.quick = None;
        }
        if let Some(a) = &self.academy {
            if a.auto_proficiency.is_some() {
                rows.proficiency = None;
            }
            if a.quick_finish_day != 0 {
                rows.quick = None;
            }
            rows.lessons
                .retain(|(id, _)| !a.lessons.contains_key(id) && !a.finished_rooms.contains(id));
        }
    }
    pub(crate) fn academy_packet(&self, now: u32) -> Option<Vec<u8>> {
        let r = self.academy_rows.as_ref()?;
        let facility = |tag| -> Option<(u32, u32)> {
            if let Some(&(level, finish)) = self
                .normal_shop
                .as_ref()
                .and_then(|s| s.facilities.get(&tag))
            {
                return if finish > now {
                    Some((level.checked_sub(1)?, finish))
                } else {
                    Some((level, 0))
                };
            }
            r.facilities.get(&tag).copied()
        };
        let (oil_well_level, oil_well_lv_up_time) = facility(1)?;
        let (gold_well_level, gold_well_lv_up_time) = facility(3)?;
        let (class_lv, class_lv_up_time) = facility(5)?;
        let a = self.academy.as_ref();
        let proficiency = a.and_then(|s| s.auto_proficiency).or(r.proficiency)?;
        let mut list = Vec::new();
        let mut quick = r.quick.unwrap_or_default();
        if let Some(s) = &self.skill_academy {
            let day =
                super::skill_academy::server_day(now, crate::login::Region::parse(&self.region)?);
            quick = if s.quick_finish_day == day {
                s.quick_finishes
            } else {
                0
            };
            list.extend(s.lessons.iter().map(|(&room_id, l)| SkillClass {
                room_id,
                ship_id: l.ship_id,
                start_time: l.start_time,
                finish_time: l.finish_time,
                skill_pos: l.skill_id,
                exp: l.exp,
            }));
        } else {
            for (_, body) in &r.lessons {
                list.push(SkillClass::decode(body.as_slice()).ok()?);
            }
        }
        if let Some(a) = a {
            list.retain(|l| {
                !a.lessons.contains_key(&l.room_id) && !a.finished_rooms.contains(&l.room_id)
            });
            list.extend(
                a.lessons
                    .iter()
                    .filter(|(id, _)| !a.finished_rooms.contains(id))
                    .map(|(_, l)| l.to_proto()),
            );
            quick = a.quick_finishes_used(super::naval_academy::day_key(now, &self.region), quick);
        }
        Some(
            Sc22001 {
                oil_well_level,
                oil_well_lv_up_time,
                gold_well_level,
                gold_well_lv_up_time,
                class_lv,
                class_lv_up_time,
                class: NavalacademyClass { proficiency },
                skill_class_list: list,
                skill_class_num: *self.capacities.get(&9)?,
                daily_finish_buff_cnt: quick,
            }
            .encode_to_vec(),
        )
    }
}
