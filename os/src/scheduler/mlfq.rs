//! Single-core multi-level feedback queues with selectable CPU accounting.

#[cfg(feature = "mlfq-accounting-test")]
use super::experiment::{AccountingExperiment, AccountingRun};
use super::{ReadyReason, SchedulingPolicy};
use alloc::collections::VecDeque;

const QUANTA: [usize; 3] = [1, 2, 4];
const LOWEST_LEVEL: usize = QUANTA.len() - 1;

struct TimeSlice {
    level: usize,
    remaining: usize,
    #[cfg(feature = "mlfq-accounting-test")]
    experiment_slot: Option<usize>,
    #[cfg(all(feature = "mlfq-test", not(feature = "mlfq-runtime")))]
    full_dispatches: u8,
    #[cfg(all(feature = "mlfq-test", not(feature = "mlfq-runtime")))]
    dispatch_ticks: u8,
    #[cfg(all(feature = "mlfq-test", not(feature = "mlfq-runtime")))]
    priority_preemptions: u8,
}

impl TimeSlice {
    fn new(initial_budget: usize) -> Self {
        Self {
            level: 0,
            remaining: initial_budget,
            #[cfg(feature = "mlfq-accounting-test")]
            experiment_slot: None,
            #[cfg(all(feature = "mlfq-test", not(feature = "mlfq-runtime")))]
            full_dispatches: 0,
            #[cfg(all(feature = "mlfq-test", not(feature = "mlfq-runtime")))]
            dispatch_ticks: 0,
            #[cfg(all(feature = "mlfq-test", not(feature = "mlfq-runtime")))]
            priority_preemptions: 0,
        }
    }
}

struct ReadyTask<T> {
    task: T,
    slice: TimeSlice,
}

pub(crate) struct Mlfq<T> {
    ready: [VecDeque<ReadyTask<T>>; QUANTA.len()],
    // Metadata follows the task. The processor owns the running task itself.
    running: Option<TimeSlice>,
    units_per_tick: usize,
    #[cfg(any(feature = "mlfq-accounting-test", feature = "mlfq-runtime"))]
    sampled_at: Option<usize>,
    #[cfg(feature = "mlfq-accounting-test")]
    experiment: Option<AccountingExperiment>,
}

impl<T> Mlfq<T> {
    pub(crate) fn new(#[cfg(feature = "mlfq-runtime")] units_per_tick: usize) -> Self {
        #[cfg(not(feature = "mlfq-runtime"))]
        let units_per_tick = 1;
        assert!(units_per_tick > 0 && units_per_tick <= usize::MAX / QUANTA[LOWEST_LEVEL]);
        Self {
            ready: core::array::from_fn(|_| VecDeque::new()),
            running: None,
            units_per_tick,
            #[cfg(any(feature = "mlfq-accounting-test", feature = "mlfq-runtime"))]
            sampled_at: None,
            #[cfg(feature = "mlfq-accounting-test")]
            experiment: None,
        }
    }

    #[cfg(any(feature = "mlfq-accounting-test", feature = "mlfq-runtime"))]
    pub(crate) fn start_running(&mut self, now: usize) {
        assert!(self.running.is_some() && self.sampled_at.is_none());
        self.sampled_at = Some(now);
    }

    #[cfg(any(feature = "mlfq-accounting-test", feature = "mlfq-runtime"))]
    pub(crate) fn account_running(&mut self, now: usize) {
        let start = self
            .sampled_at
            .replace(now)
            .expect("sampling without dispatch");
        let elapsed = now.wrapping_sub(start);
        #[cfg(feature = "mlfq-runtime")]
        {
            let slice = self.running.as_mut().expect("sampling without task");
            slice.remaining = slice.remaining.saturating_sub(elapsed);
        }
        #[cfg(feature = "mlfq-accounting-test")]
        let slice = self.running.as_ref().expect("sampling without task");
        #[cfg(feature = "mlfq-accounting-test")]
        if let Some(slot) = slice.experiment_slot {
            self.experiment_mut(slot).cpu += elapsed;
        }
    }

    #[cfg(feature = "mlfq-accounting-test")]
    pub(crate) fn begin_experiment(&mut self, owner: usize) -> bool {
        if self.experiment.is_some() {
            return false;
        }
        self.experiment = Some(AccountingExperiment::new(owner));
        true
    }

    #[cfg(feature = "mlfq-accounting-test")]
    pub(crate) fn enqueue_experiment_worker(&mut self, task: T, slot: usize) {
        let slice = TimeSlice {
            experiment_slot: Some(slot),
            ..TimeSlice::new(QUANTA[0] * self.units_per_tick)
        };
        self.ready[0].push_back(ReadyTask { task, slice });
    }

    #[cfg(feature = "mlfq-accounting-test")]
    pub(crate) fn take_experiment(&mut self, owner: usize) -> Option<[AccountingRun; 2]> {
        let experiment = self.experiment.as_ref()?;
        if experiment.owner != owner || !experiment.runs.iter().all(|run| run.finished) {
            return None;
        }
        self.experiment.take().map(|experiment| experiment.runs)
    }

    #[cfg(feature = "mlfq-accounting-test")]
    fn experiment_mut(&mut self, slot: usize) -> &mut AccountingRun {
        &mut self
            .experiment
            .as_mut()
            .expect("worker without experiment")
            .runs[slot]
    }

    /// Test ABI: level [1:0], remaining ticks [4:2], completed full dispatches
    /// at Q0/Q1/Q2 [7:5], higher-priority preemptions before expiry [15:8].
    #[cfg(all(feature = "mlfq-test", not(feature = "mlfq-runtime")))]
    pub(crate) fn test_snapshot(&self) -> isize {
        let slice = self
            .running
            .as_ref()
            .expect("test snapshot without dispatch");
        (slice.level
            | (slice.remaining << 2)
            | (usize::from(slice.full_dispatches) << 5)
            | (usize::from(slice.priority_preemptions) << 8)) as isize
    }
}

impl<T> SchedulingPolicy<T> for Mlfq<T> {
    const NAME: &'static str = if cfg!(feature = "mlfq-runtime") {
        if cfg!(feature = "mlfq-accounting-test") {
            "mlfq-runtime-test"
        } else {
            "mlfq-runtime"
        }
    } else if cfg!(feature = "mlfq-accounting-test") {
        "mlfq-accounting-test"
    } else if cfg!(feature = "mlfq-test") {
        "mlfq-test"
    } else {
        "mlfq"
    };

    fn enqueue(&mut self, task: T, reason: ReadyReason) {
        let mut slice = match reason {
            ReadyReason::New => TimeSlice::new(QUANTA[0] * self.units_per_tick),
            ReadyReason::Yielded | ReadyReason::Preempted => {
                #[cfg(any(feature = "mlfq-accounting-test", feature = "mlfq-runtime"))]
                {
                    self.sampled_at.take().expect("requeue without timestamp");
                }
                self.running.take().expect("requeue without dispatch")
            }
        };
        #[cfg(feature = "mlfq-accounting-test")]
        if matches!(reason, ReadyReason::Yielded)
            && let Some(slot) = slice.experiment_slot
        {
            self.experiment_mut(slot).yields += 1;
        }
        // An interrupted slice gets its unused budget and keeps its place in
        // its own queue. A voluntary yield always goes to the tail.
        if matches!(reason, ReadyReason::Preempted) && slice.remaining > 0 {
            #[cfg(all(feature = "mlfq-test", not(feature = "mlfq-runtime")))]
            {
                slice.priority_preemptions = slice.priority_preemptions.saturating_add(1);
            }
            self.ready[slice.level].push_front(ReadyTask { task, slice });
            return;
        }
        if slice.remaining == 0 {
            #[cfg(feature = "mlfq-accounting-test")]
            if slice.level < LOWEST_LEVEL
                && let Some(slot) = slice.experiment_slot
            {
                self.experiment
                    .as_mut()
                    .expect("worker without experiment")
                    .record_demotion(slot, slice.level);
            }
            slice.level = (slice.level + 1).min(LOWEST_LEVEL);
            slice.remaining = QUANTA[slice.level] * self.units_per_tick;
        }
        self.ready[slice.level].push_back(ReadyTask { task, slice });
    }

    fn dequeue(&mut self) -> Option<T> {
        assert!(self.running.is_none(), "dispatch still active");
        let ReadyTask { task, slice } = self.ready.iter_mut().find_map(VecDeque::pop_front)?;
        #[cfg(all(feature = "mlfq-test", not(feature = "mlfq-runtime")))]
        let slice = TimeSlice {
            dispatch_ticks: 0,
            ..slice
        };
        self.running = Some(slice);
        Some(task)
    }

    fn on_timer_tick(&mut self) -> bool {
        let slice = self.running.as_mut().expect("timer tick without dispatch");
        #[cfg(not(feature = "mlfq-runtime"))]
        {
            slice.remaining -= 1;
        }
        #[cfg(all(feature = "mlfq-test", not(feature = "mlfq-runtime")))]
        {
            slice.dispatch_ticks += 1;
            if usize::from(slice.dispatch_ticks) == QUANTA[slice.level] {
                slice.full_dispatches |= 1 << slice.level;
            }
        }
        slice.remaining == 0
            || self.ready[..slice.level]
                .iter()
                .any(|queue| !queue.is_empty())
    }

    fn on_exit(&mut self) {
        let _slice = self.running.take().expect("exit without dispatch");
        #[cfg(any(feature = "mlfq-accounting-test", feature = "mlfq-runtime"))]
        self.sampled_at.take().expect("exit without timestamp");
        #[cfg(feature = "mlfq-accounting-test")]
        if let Some(slot) = _slice.experiment_slot {
            self.experiment_mut(slot).finished = true;
        }
    }
}
