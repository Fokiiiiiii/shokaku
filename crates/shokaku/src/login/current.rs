use crate::player::document::PlayerDocument;
use prost::Message;

impl PlayerDocument {
    pub(crate) fn current_login_packet(&self, id: u16, now: u32) -> Option<Vec<u8>> {
        match id {
            11000 | 11002 => self.clock_packet(id, None),
            22300 => self.handbook_packet(None),
            12101 => crate::fleet::formation::snapshot_payload(
                self.formation_fields.as_ref()?,
                self.fleet_groups.as_deref()?,
            ),
            33114 => {
                let level = crate::wire::WireMessage::parse(&self.profile_packet(None, false)?)?
                    .last_varint(3)?
                    .try_into()
                    .ok()?;
                Some(crate::world::state::login_state(level, self.world.as_ref()).encode_to_vec())
            }
            22001 => self.academy_packet(now),
            11003 => self.profile_packet(None, true),
            30001 => Some(
                if let Some(mail) = &self.mailbox {
                    mail.counts()
                } else {
                    let (unread_number, total_number) = self.mail_counts?;
                    crate::proto::Sc30001 {
                        unread_number,
                        total_number,
                    }
                }
                .encode_to_vec(),
            ),
            30101 => Some(
                if let Some(comp) = &self.compensation {
                    crate::mail::compensation::login_notification(comp, now)?
                } else {
                    let (number, max_timestamp) = self.compensation_counts?;
                    crate::proto::Sc30101 {
                        number,
                        max_timestamp,
                    }
                }
                .encode_to_vec(),
            ),
            50000 => crate::social::friend_social::project(&[], self.friend_social.as_ref()?),
            63000 => self.research_packet(now),
            63100 => self.blueprint_packet(now),
            12201 => self.skin_packet(None, now),
            11210 if self.empty_permanent_list => Some(
                crate::proto::Sc11210 {
                    permanent_now: vec![0],
                    ..Default::default()
                }
                .encode_to_vec(),
            ),
            11210 => Some(self.activity_permanent.as_ref()?.list().encode_to_vec()),
            28000 => crate::dorm3d::rows::packet(
                self.apartment_order.as_ref()?,
                self.dorm3d.as_ref()?,
                now,
                crate::login::Region::parse(&self.region)?,
            ),
            11200 => self.activity_packet(),
            13002 => Some(self.commission_list.as_ref()?.packet(self).encode_to_vec()),
            13201 => self.daily_rows.as_ref()?.packet(self, now),
            12024 => Some(self.build_counters.as_ref()?.current(self)?.encode_to_vec()),
            13000 if let Some(order) = &self.session_fields => Some(super::field_order::packet(
                order,
                &[1, 2],
                |tag| match tag {
                    1 => Some(crate::wire::WireValue::Varint(
                        crate::chapter::campaign::fleet_supply::repair_count(self, now, None)
                            .into(),
                    )),
                    2 => self
                        .chapter_session
                        .clone()
                        .map(crate::wire::WireValue::LengthDelimited),
                    _ => None,
                },
            )),
            13000 if self.chapter_session_current => Some(crate::chapter::rows::session_packet(
                crate::chapter::campaign::fleet_supply::repair_count(self, now, None),
                self.chapter_session.as_deref(),
            )),
            13001 if self.chapter_owned_fields.is_some() => self.campaign_packet(now),
            13001 => crate::chapter::rows::packet(
                self.chapter_layout.as_ref()?,
                &self.chapter_progress,
                self.chapter_records_changed
                    .map(|_| &self.chapter_auto_records),
            ),
            14001 => self.equipment_layout.as_ref()?.packet(
                &self.equipment.as_ref()?.counts,
                self.spweapons.as_ref(),
                self.weapons_pristine,
            ),
            14101 => Some(crate::inventory::equipment_skins::packet(
                self.equipment_skin_order.as_ref()?,
                &self.equipment_skin_rows,
            )),
            15001 => {
                let (mut packet, added) = crate::inventory::item_rows::parts(
                    self.item_layout.as_ref()?,
                    self.inventory.as_ref()?.current.as_ref()?,
                    self.item_limits.as_ref(),
                    None,
                )?;
                packet.extend(added);
                Some(packet)
            }
            16200 => {
                let shop = self.month_shop.as_ref()?;
                let month = crate::minigame::game_room_settlement::month(now, &self.region);
                let captured = self
                    .clock_rows
                    .as_ref()
                    .map(|clock| clock.captured_month(&self.region));
                Some(
                    shop.packet(shop.login_month(month, captured))?
                        .encode_to_vec(),
                )
            }
            17001 if self.collection_award_rows.is_some() && self.trophies.is_some() => {
                self.collection_packet(None)
            }
            17001 => {
                let mut packet = crate::ship::collection_rows::packet(
                    self.collection_layout.as_ref()?,
                    &self.collection_groups,
                    self.collection_award_rows.as_ref(),
                    self.trophies.as_ref(),
                )?;
                crate::ship::collection_rows::append_new_awards(
                    &mut packet,
                    self.collection_award_rows.as_ref(),
                );
                self.append_trophies(&mut packet);
                Some(packet)
            }
            19001 => Some(self.backyard.as_ref()?.snapshot.clone()),
            20001 => self.tasks.as_ref()?.login_packet(
                self,
                None,
                now,
                crate::login::Region::parse(&self.region)?,
            ),
            20101 => self.tasks.as_ref()?.weekly_packet(),
            20201 => self.activity_task_progress.as_ref()?.wire_packet(),
            25001 => {
                let usage = self
                    .meowfficer_economy
                    .as_ref()
                    .map(|s| crate::meowfficer::economy::usage(&s.purchase, now, &self.region));
                if let Some(cats) = &self.meowfficer {
                    let mut packet = crate::meowfficer::overview::login_packet(cats);
                    if let Some(n) = usage {
                        packet.usage_count = n;
                    }
                    Some(packet.encode_to_vec())
                } else {
                    Some(super::field_order::packet(
                        self.cat_fields.as_ref()?,
                        &[3],
                        |_| {
                            usage
                                .or(self.cat_usage)
                                .map(|n| crate::wire::WireValue::Varint(n.into()))
                        },
                    ))
                }
            }
            26120 => self.game_room_push.clone(),
            64000 => {
                let mut p = self.fleet_technology.as_ref()?.packet(
                    self.fleet_technology_order.as_ref()?,
                    self.fleet_technology_attr_additions
                        .as_deref()
                        .unwrap_or(&[]),
                    &self.fleet_extra_groups,
                );
                if self.fleet_technology_attr_additions.is_none() {
                    p.techset_list = self
                        .fleet_extra_attrs
                        .iter()
                        .map(|b| crate::proto::Techset::decode(b.as_slice()).ok())
                        .collect::<Option<_>>()?;
                }
                Some(p.encode_to_vec())
            }
            _ => None,
        }
    }
}
