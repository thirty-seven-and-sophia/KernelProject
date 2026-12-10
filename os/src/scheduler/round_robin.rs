// FIFO operations moved from KernelProject v0.1.0 task/manager.rs (GPL-3.0),
// derived from rCore-Tutorial-v3 Chapter 6. See docs/source-attribution.md.
//! Round-robin ready queue.

use super::{ReadyReason, SchedulingPolicy};
use alloc::collections::VecDeque;

pub(crate) struct RoundRobin<T> {
    ready: VecDeque<T>,
}

impl<T> RoundRobin<T> {
    pub(crate) fn new() -> Self {
        Self {
            ready: VecDeque::new(),
        }
    }
}

impl<T> SchedulingPolicy<T> for RoundRobin<T> {
    const NAME: &'static str = "rr";

    fn enqueue(&mut self, task: T, _reason: ReadyReason, _now: usize) {
        self.ready.push_back(task);
    }

    fn dequeue(&mut self, _now: usize) -> Option<T> {
        self.ready.pop_front()
    }

    fn on_timer_tick(&mut self, _now: usize) -> bool {
        true
    }

    fn on_exit(&mut self) {}
}
