use super::Projection;
use prost::Message;

impl Projection<'_> {
    pub(super) fn activities(&self, mut payload: Vec<u8>) -> Option<Vec<u8>> {
        let doc = self.doc;
        let now = self.now;
        let data = self.data;
        let snapshot = self.snapshot;
        if let Some(data) = data {
            let mut activities = crate::proto::Sc11200::decode(payload.as_slice()).ok()?;
            if let Some(battle) = &doc.battle_packets {
                battle
                    .cooperative_progress
                    .project_activities(&mut activities);
            }
            if doc.account_creation.is_some() {
                crate::activity::operations::add_meta_activity(&mut activities, data);
            }
            crate::activity::love_letter::project(&mut activities, data, now, &doc.region);
            crate::fleet::technology_research::project_catchup_activity(
                &mut activities,
                data,
                now,
                &doc.region,
                doc.technology_research.as_ref(),
            );
            payload = activities.encode_to_vec();
        }
        if doc.activity_permanent.is_some() {
            payload = self.permanent_activities(payload)?;
        }
        if let Some(state) = &doc.gm_event {
            payload = crate::gm::event::project(&payload, state, now, data)?;
        }
        if let Some(data) = data {
            payload =
                crate::player::exercise::project_activity(&payload, now, snapshot.region, data)?;
        }
        if let Some(shop) = &doc.activity_shop_purchases {
            payload = shop.project_tickets(&payload)?;
        }
        if let Some(charge) = &doc.charge_state
            && !charge.passes.is_empty()
        {
            payload = crate::shop::charge::project_passes(&payload, charge, now)?;
        }
        if !doc.shop_activity_points.is_empty()
            || doc
                .activity_rows
                .values()
                .any(|r| r.changed_amount().is_some())
        {
            let mut activities = crate::proto::Sc11200::decode(payload.as_slice()).ok()?;
            let mut amounts = doc.changed_amounts();
            for activity in &mut activities.activity_list {
                if let Some(n) = amounts
                    .get_mut(&activity.id)
                    .and_then(|q| q.pop_front())
                    .flatten()
                {
                    activity.data1 = Some(n);
                } else if let Some(points) = doc.shop_activity_points.get(&activity.id) {
                    activity.data1 =
                        Some(activity.data1.unwrap_or_default().saturating_add(*points));
                }
            }
            payload = activities.encode_to_vec();
        }
        Some(payload)
    }

    fn permanent_activities(&self, mut payload: Vec<u8>) -> Option<Vec<u8>> {
        let state = self.doc.activity_permanent.as_ref()?;
        let now = self.now;
        let mut permanent = crate::proto::Sc11200::decode(payload.as_slice()).ok()?;
        for (&id, bytes) in &state.fleets {
            if let Some(current) = permanent.activity_list.iter_mut().find(|row| row.id == id)
                && let Ok(saved) = crate::proto::Activityinfo::decode(bytes.as_slice())
            {
                current.group_list = saved.group_list;
            }
        }
        for &id in &state.running {
            if state.imported_running.contains(&id) && !state.fleets.contains_key(&id) {
                continue;
            }
            let mut info = state
                .fleets
                .get(&id)
                .and_then(|bytes| crate::proto::Activityinfo::decode(bytes.as_slice()).ok())
                .unwrap_or(crate::proto::Activityinfo {
                    id,
                    stop_time: 0,
                    ..Default::default()
                });
            info.id = id;
            if let Some(current) = permanent.activity_list.iter_mut().find(|row| row.id == id) {
                *current = info;
            } else {
                permanent.activity_list.push(info);
            }
        }
        for (&id, bytes) in &state.rerun_activities {
            let Ok(mut info) = crate::proto::Activityinfo::decode(bytes.as_slice()) else {
                continue;
            };
            if info.stop_time != 0 && info.stop_time <= now {
                continue;
            }
            if let Some(saved) = state
                .fleets
                .get(&id)
                .and_then(|bytes| crate::proto::Activityinfo::decode(bytes.as_slice()).ok())
            {
                info.group_list = saved.group_list;
            }
            if let Some(current) = permanent.activity_list.iter_mut().find(|row| row.id == id) {
                *current = info;
            } else {
                permanent.activity_list.push(info);
            }
        }
        state.project_operations(&mut permanent.activity_list);
        payload = permanent.encode_to_vec();
        Some(payload)
    }

    pub(super) fn rerun_progress(&self, mut payload: Vec<u8>) -> Option<Vec<u8>> {
        let doc = self.doc;
        if let Some(state) = &doc.activity_permanent {
            let mut rerun = crate::proto::Sc11213::decode(payload.as_slice()).ok()?;
            rerun.activity_re_timer_id = state.rerun_timer_id;
            rerun.activity_re_id = state.rerun_activity_id;
            rerun.finish_re_id = state.rerun_finished.iter().copied().collect();
            payload = rerun.encode_to_vec();
        }
        Some(payload)
    }

    pub(super) fn activity_tasks(&self, mut payload: Vec<u8>) -> Option<Vec<u8>> {
        let doc = self.doc;
        let now = self.now;
        let data = self.data;
        let snapshot = self.snapshot;
        if let Some(data) = data {
            payload = crate::activity::task_progress::login_tasks(snapshot, data, now, doc)?;
        } else if let Some(progress) = &doc.activity_task_progress {
            payload = match progress.wire_packet() {
                Some(bytes) => bytes,
                None => crate::activity::task_progress::project(&payload, progress)?,
            };
        }
        Some(payload)
    }

    pub(super) fn activity_task_delta(&self, mut payload: Vec<u8>) -> Option<Vec<u8>> {
        let data = self.data;
        if let Some(data) = data {
            let initial = self.activity_tasks(self.snapshot.payload(20201)?.to_vec())?;
            payload = crate::activity::task_progress::login_delta(&payload, &initial, data)?;
        }
        Some(payload)
    }

    pub(super) fn weekly_tasks(&self, mut payload: Vec<u8>) -> Option<Vec<u8>> {
        let doc = self.doc;
        let now = self.now;
        let data = self.data;
        let snapshot = self.snapshot;
        if doc.tasks.is_some() || data.is_some() {
            payload = crate::activity::tasks::project_weekly(
                &payload,
                doc.tasks.as_ref(),
                now,
                snapshot.region,
                doc.commander_level_exp(data).map(|p| p.0).or_else(|| {
                    crate::proto::Sc11003::decode(snapshot.payload(11003)?)
                        .ok()
                        .map(|p| p.level)
                })?,
                data,
            )?;
        }
        Some(payload)
    }

    pub(super) fn tasks(
        &self,
        mut payload: Vec<u8>,
        original: &crate::protocol::Frame,
    ) -> Option<Vec<u8>> {
        let doc = self.doc;
        let now = self.now;
        let data = self.data;
        let snapshot = self.snapshot;
        let current = doc.tasks.as_ref().and_then(|state| state.packet());
        let baseline = current.as_deref().unwrap_or(&original.payload);
        payload = if current.is_some() {
            crate::activity::tasks::expire_payload(baseline.to_vec(), now, snapshot.region)?
        } else {
            crate::activity::tasks::project_at(&payload, doc.tasks.as_ref(), now, snapshot.region)?
        };
        if let Some(research) = &doc.technology_research
            && !research.task_progress.is_empty()
        {
            use prost::Message;
            let mut state = crate::proto::Sc20001::decode(payload.as_slice()).ok()?;
            for task in &mut state.info {
                if task.submit_time == 0
                    && let Some(progress) = research.task_progress.get(&task.id)
                {
                    task.progress = task.progress.max(*progress);
                }
            }
            payload = state.encode_to_vec();
        }
        let dorm_task_id = data
            .and_then(crate::dorm3d::weekly::config)
            .map(|(id, _, _)| id);
        payload = crate::dorm3d::weekly::project(
            &payload,
            baseline,
            doc.dorm3d.as_ref(),
            dorm_task_id,
            now,
            snapshot.region,
        )?;
        Some(payload)
    }
}
