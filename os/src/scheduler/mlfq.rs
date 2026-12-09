//! Single-core multi-level feedback queues with tick-based time slices.

use super::{ReadyReason, SchedulingPolicy};
use alloc::collections::VecDeque;

const QUANTA: [u8; 3] = [1, 2, 4];
const LOWEST_LEVEL: usize = QUANTA.len() - 1;

struct TimeSlice {
    level: usize,
    remaining: u8,
    #[cfg(feature = "mlfq-test")]
    full_dispatches: u8,
    #[cfg(feature = "mlfq-test")]
    dispatch_ticks: u8,
    #[cfg(feature = "mlfq-test")]
    priority_preemptions: u8,
}

impl TimeSlice {
    fn new() -> Self {
        Self {
            level: 0,
            remaining: QUANTA[0],
            #[cfg(feature = "mlfq-test")]
            full_dispatches: 0,
            #[cfg(feature = "mlfq-test")]
            dispatch_ticks: 0,
            #[cfg(feature = "mlfq-test")]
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
}

impl<T> Mlfq<T> {
    pub(crate) fn new() -> Self {
        Self {
            ready: core::array::from_fn(|_| VecDeque::new()),
            running: None,
        }
    }

    /// Test ABI: level [1:0], remaining ticks [4:2], completed full dispatches
    /// at Q0/Q1/Q2 [7:5], higher-priority preemptions before expiry [15:8].
    #[cfg(feature = "mlfq-test")]
    pub(crate) fn test_snapshot(&self) -> isize {
        let slice = self
            .running
            .as_ref()
            .expect("test snapshot without dispatch");
        (slice.level
            | (usize::from(slice.remaining) << 2)
            | (usize::from(slice.full_dispatches) << 5)
            | (usize::from(slice.priority_preemptions) << 8)) as isize
    }
}

impl<T> SchedulingPolicy<T> for Mlfq<T> {
    const NAME: &'static str = if cfg!(feature = "mlfq-test") {
        "mlfq-test"
    } else {
        "mlfq"
    };

    fn enqueue(&mut self, task: T, reason: ReadyReason) {
        let mut slice = match reason {
            ReadyReason::New => TimeSlice::new(),
            ReadyReason::Yielded | ReadyReason::Preempted => {
                self.running.take().expect("requeue without dispatch")
            }
        };
        // An interrupted slice gets its unused budget and keeps its place in
        // its own queue. A voluntary yield always goes to the tail.
        if matches!(reason, ReadyReason::Preempted) && slice.remaining > 0 {
            #[cfg(feature = "mlfq-test")]
            {
                slice.priority_preemptions = slice.priority_preemptions.saturating_add(1);
            }
            self.ready[slice.level].push_front(ReadyTask { task, slice });
            return;
        }
        if slice.remaining == 0 {
            slice.level = (slice.level + 1).min(LOWEST_LEVEL);
            slice.remaining = QUANTA[slice.level];
        }
        self.ready[slice.level].push_back(ReadyTask { task, slice });
    }

    fn dequeue(&mut self) -> Option<T> {
        assert!(self.running.is_none(), "dispatch still active");
        let ReadyTask { task, slice } = self.ready.iter_mut().find_map(VecDeque::pop_front)?;
        #[cfg(feature = "mlfq-test")]
        let slice = TimeSlice {
            dispatch_ticks: 0,
            ..slice
        };
        self.running = Some(slice);
        Some(task)
    }

    fn on_timer_tick(&mut self) -> bool {
        let slice = self.running.as_mut().expect("timer tick without dispatch");
        slice.remaining -= 1;
        #[cfg(feature = "mlfq-test")]
        {
            slice.dispatch_ticks += 1;
            if slice.dispatch_ticks == QUANTA[slice.level] {
                slice.full_dispatches |= 1 << slice.level;
            }
        }
        slice.remaining == 0
            || self.ready[..slice.level]
                .iter()
                .any(|queue| !queue.is_empty())
    }

    fn on_exit(&mut self) {
        self.running.take().expect("exit without dispatch");
    }
}
