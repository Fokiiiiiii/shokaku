use crate::{
    inventory::ledger::{Cost, DropKind, Inventory, Ledger},
    meowfficer::build::initial_state,
    network::router::{Commander, Ctx},
    player::document::MeowfficerState,
    proto::{Cs25037, Sc25001, Sc25038},
};
use prost::Message;

const TOOL_ID: u32 = 20010;
const TOOL_SECONDS: u32 = 1200;
const WORKERS: usize = 4;

fn plan(state: &MeowfficerState, available: u64, now: u32) -> (Vec<(usize, u64)>, u64, u32, u32) {
    let mut indices: Vec<_> = state
        .boxes
        .iter()
        .enumerate()
        .filter(|(_, b)| b.finish_time > now)
        .map(|(i, _)| i)
        .collect();
    indices.sort_by_key(|&i| (state.boxes[i].begin_time > now, i));
    let mut remaining = available;
    let mut used = 0u64;
    let mut affected = 0u32;
    let mut finished = 0u32;
    let mut reductions = Vec::new();
    for i in indices {
        if remaining == 0 {
            break;
        }
        let b = &state.boxes[i];
        let duration = b.finish_time.saturating_sub(b.begin_time.max(now));
        let needed = u64::from(duration.div_ceil(TOOL_SECONDS));
        if needed == 0 {
            continue;
        }
        let take = needed.min(remaining);
        remaining -= take;
        used += take;
        affected += 1;
        if take == needed {
            finished += 1;
        }
        reductions.push((i, take));
    }
    (reductions, used, affected, finished)
}

fn accelerate(
    state: &mut MeowfficerState,
    inventory: &Inventory,
    ledger: &Ledger,
    now: u32,
    request: &Cs25037,
) -> Result<Ledger, ()> {
    let available = inventory.effective(ledger).balance(DropKind::Item, TOOL_ID);
    let mut matched = None;
    for elapsed in 0..=5 {
        let sent_at = now.saturating_sub(elapsed);
        let candidate = plan(state, available, sent_at);
        if candidate.1 != 0
            && u64::from(request.item_cnt) == candidate.1
            && request.affect_cnt == candidate.2
            && request.finish_cnt == candidate.3
        {
            matched = Some(candidate);
            break;
        }
    }
    let (reductions, used, _, _) = matched.ok_or(())?;
    let spent = inventory
        .spend(
            ledger,
            &[Cost {
                kind: DropKind::Item,
                id: TOOL_ID,
                count: used,
            }],
        )
        .map_err(|_| ())?;
    let still_running: Vec<_> = reductions
        .into_iter()
        .filter(|(index, _)| state.boxes[*index].finish_time > now)
        .collect();
    apply_reductions(state, now, &still_running, TOOL_SECONDS);
    Ok(spent)
}

pub(crate) fn accelerate_box(
    state: &mut MeowfficerState,
    inventory: &Inventory,
    ledger: &Ledger,
    cost: Cost,
    box_id: u32,
    now: u32,
    seconds: u32,
) -> Result<Ledger, ()> {
    let index = state
        .boxes
        .iter()
        .position(|b| b.id == box_id && b.begin_time <= now && b.finish_time > now)
        .ok_or(())?;
    let count = cost.count;
    let spent = inventory.spend(ledger, &[cost]).map_err(|_| ())?;
    apply_reductions(state, now, &[(index, count)], seconds);
    Ok(spent)
}

fn apply_reductions(
    state: &mut MeowfficerState,
    now: u32,
    reductions: &[(usize, u64)],
    seconds: u32,
) {
    let mut free = [now; WORKERS];
    let mut waiting = Vec::new();
    for (i, b) in state
        .boxes
        .iter()
        .enumerate()
        .filter(|(_, b)| b.finish_time > now)
    {
        if b.begin_time > now {
            waiting.push(i);
        }
    }
    for &(i, amount) in reductions {
        let b = &mut state.boxes[i];
        let start = b.begin_time.max(now);
        b.finish_time = b
            .finish_time
            .saturating_sub(
                amount
                    .saturating_mul(u64::from(seconds))
                    .min(u64::from(u32::MAX)) as u32,
            )
            .max(start);
    }
    for b in &state.boxes {
        if b.begin_time <= now
            && b.finish_time > now
            && let Some(slot) = free.iter_mut().min()
        {
            *slot = b.finish_time.max(now);
        }
    }
    waiting.sort_by_key(|&i| (state.boxes[i].begin_time, state.boxes[i].id));
    for i in waiting {
        let b = &mut state.boxes[i];
        let slot = free.iter_mut().min().unwrap();
        let duration = b.finish_time.saturating_sub(b.begin_time);
        b.begin_time = (*slot).min(b.begin_time).max(now);
        b.finish_time = b.begin_time + duration;
        *slot = b.finish_time;
    }
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, request: Cs25037) -> Option<Sc25038> {
    let snapshot = ctx.snapshot?;
    let inventory = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    let base = initial_state(Sc25001::decode(snapshot.payload(25001)?).ok()?);
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc.meowfficer.clone().unwrap_or(base);
        let ledger = accelerate(
            &mut state,
            &inventory,
            &doc.inventory.clone().unwrap_or_default(),
            ctx.clock.unix_seconds(),
            &request,
        )?;
        doc.meowfficer = Some(state);
        doc.inventory = Some(ledger);
        Ok::<_, ()>(())
    })?;
    Some(Sc25038 {
        result: u32::from(result.is_err()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        player::document::MeowfficerBox,
        proto::{Iteminfo, Sc11003, Sc15001},
    };

    #[test]
    fn quick_finish_validates_counts_and_reschedules_waiting() {
        let inventory = Inventory::from_login(
            &Sc11003::default().encode_to_vec(),
            &Sc15001 {
                item_list: vec![Iteminfo {
                    id: TOOL_ID,
                    count: 2,
                }],
                ..Default::default()
            }
            .encode_to_vec(),
        )
        .unwrap();
        let mut state = MeowfficerState::default();
        for id in 1..=5 {
            state.boxes.push(MeowfficerBox {
                id,
                begin_time: if id == 5 { 2500 } else { 100 },
                finish_time: if id == 5 { 4900 } else { 2500 },
                pool_id: 1,
                selected_template: None,
            });
        }
        let invalid = Cs25037 {
            item_cnt: 2,
            affect_cnt: 2,
            finish_cnt: 0,
        };
        assert!(accelerate(&mut state, &inventory, &Ledger::default(), 100, &invalid).is_err());
        assert_eq!(state.boxes[0].finish_time, 2500);
        let request = Cs25037 {
            item_cnt: 2,
            affect_cnt: 1,
            finish_cnt: 1,
        };
        let ledger = accelerate(&mut state, &inventory, &Ledger::default(), 100, &request).unwrap();
        assert_eq!(
            inventory
                .effective(&ledger)
                .balance(DropKind::Item, TOOL_ID),
            0
        );
        assert_eq!(
            (
                state.boxes[0].finish_time,
                state.boxes[4].begin_time,
                state.boxes[4].finish_time
            ),
            (100, 100, 2500)
        );
    }

    #[test]
    fn quick_finish_accepts_client_count_at_one_item_time_boundary() {
        let inventory = Inventory::from_login(
            &Sc11003::default().encode_to_vec(),
            &Sc15001 {
                item_list: vec![Iteminfo {
                    id: TOOL_ID,
                    count: 2,
                }],
                ..Default::default()
            }
            .encode_to_vec(),
        )
        .unwrap();
        let mut state = MeowfficerState {
            boxes: vec![
                MeowfficerBox {
                    id: 1,
                    begin_time: 100,
                    finish_time: 1301,
                    ..Default::default()
                },
                MeowfficerBox {
                    id: 2,
                    begin_time: 250,
                    finish_time: 1500,
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        let ledger = accelerate(
            &mut state,
            &inventory,
            &Ledger::default(),
            101,
            &Cs25037 {
                item_cnt: 2,
                affect_cnt: 1,
                finish_cnt: 1,
            },
        )
        .unwrap();
        assert_eq!(state.boxes[0].finish_time, 101);
        assert_eq!(
            (
                state.boxes[1].begin_time,
                state.boxes[1].finish_time - state.boxes[1].begin_time
            ),
            (101, 1250)
        );
        assert_eq!(
            inventory
                .effective(&ledger)
                .balance(DropKind::Item, TOOL_ID),
            0
        );
    }
}
