use std::cmp::Reverse;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use crate::client::policy::{Capacity, Policy, WaitingTask};
use crate::client::recording::{Counters, TaskRecord};
use crate::client::workload::{CPU_BUDGET, NUM_WORKERS, Task};
use crate::engine::Pool;

const AGING_THRESHOLD: Duration = Duration::from_millis(60);

#[derive(Default)]
pub(crate) struct Solution {
    q: VecDeque<WaitingTask>,
}

impl Policy for Solution {
    fn push(&mut self, j: WaitingTask) {
        self.q.push_back(j);
    }

    fn pop(&mut self, f: Capacity, now: Duration) -> Option<WaitingTask> {
        if self.q.is_empty() || f.slots == 0 {
            return None;
        }

        // If the oldest job has aged past the threshold, avoid letting smaller
        // jobs eat up the CPU budget it needs when it fits or soon will.
        if let Some(oldest) = self.q.front() {
            if now.saturating_sub(oldest.arrived_at) >= AGING_THRESHOLD {
                if f.fits(oldest) {
                    return self.q.pop_front();
                }
                if f.budget >= oldest.task.cpu_cost {
                    let spare_budget = f.budget - oldest.task.cpu_cost;
                    let idx = self
                        .q
                        .iter()
                        .enumerate()
                        .skip(1)
                        .filter(|(_, j)| f.fits(j) && j.task.cpu_cost <= spare_budget)
                        .min_by_key(|(_, j)| (j.task.duration_ms, Reverse(j.task.cpu_cost)))
                        .map(|(i, _)| i)?;
                    return self.q.remove(idx);
                }
                return None;
            }
        }

        // Otherwise pick the best fitting job:
        // 1. Aged tasks first (oldest arrival first)
        // 2. Shorter duration_ms first (reduces average wait & frees worker slots)
        // 3. Higher cpu_cost first as tie-breaker (packs heavy Cpu jobs early)
        let idx = self
            .q
            .iter()
            .enumerate()
            .filter(|(_, j)| f.fits(j))
            .min_by_key(|(_, j)| {
                let is_aged = now.saturating_sub(j.arrived_at) >= AGING_THRESHOLD;
                (
                    !is_aged,
                    if is_aged {
                        j.arrived_at
                    } else {
                        Duration::ZERO
                    },
                    j.task.duration_ms,
                    Reverse(j.task.cpu_cost),
                    j.arrived_at,
                )
            })
            .map(|(i, _)| i)?;

        self.q.remove(idx)
    }

    fn len(&self) -> usize {
        self.q.len()
    }
}

impl Solution {
    pub(crate) fn on_dispatch(c: &mut Counters, t: &Task) {
        c.workers_reserved += 1;
        c.dispatched += 1;
        c.cpu_reserved += t.cpu_cost;

        if c.workers_reserved > c.peak_workers {
            c.peak_workers = c.workers_reserved;
        }
        if c.cpu_reserved > c.peak_cpu {
            c.peak_cpu = c.cpu_reserved;
        }
    }

    pub(crate) fn on_start(c: &mut Counters, _t: &Task) {
        c.started += 1;
    }

    pub(crate) fn free_cap(c: &Counters) -> Capacity {
        Capacity {
            slots: NUM_WORKERS.saturating_sub(c.workers_reserved),
            budget: CPU_BUDGET.saturating_sub(c.cpu_reserved),
        }
    }

    pub(crate) fn should_stop(c: &Counters, empty: bool, arrivals_closed: bool) -> bool {
        empty && arrivals_closed && c.workers_reserved == 0
    }

    pub(crate) fn run_worker(
        w: usize,
        rx: Arc<Mutex<mpsc::Receiver<WaitingTask>>>,
        p: Arc<Pool>,
    ) -> Vec<TaskRecord> {
        let mut v = Vec::new();
        loop {
            let item = {
                let guard = rx.lock().expect("worker receiver mutex poisoned");
                guard.recv()
            };
            let Ok(x) = item else {
                break;
            };
            let t = x.task;
            let a = p.start_task(w, &t);
            t.run();
            let b = p.finish_task(w, &t);
            v.push(TaskRecord {
                id: t.id,
                kind: t.kind,
                worker_id: w,
                cpu_cost: t.cpu_cost,
                requested_duration_ms: t.duration_ms,
                arrival: x.arrived_at,
                start: a.saturating_duration_since(p.origin()),
                finish: b.saturating_duration_since(p.origin()),
            });
        }
        v
    }
}
