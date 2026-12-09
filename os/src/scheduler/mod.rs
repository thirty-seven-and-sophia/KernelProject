//! Policy for choosing among runnable tasks.

mod round_robin;

pub(crate) use round_robin::RoundRobin;

/// The transition that made a task eligible for dispatch.
pub(crate) enum ReadyReason {
    New,
    Yielded,
    Preempted,
}

/// Owns ready entries and selects the next entry to dispatch.
///
/// Callers retain responsibility for task state and context switching. Each
/// entry represents one ready task and is consumed by a successful dequeue.
pub(crate) trait SchedulingPolicy<T> {
    fn enqueue(&mut self, task: T, reason: ReadyReason);
    fn dequeue(&mut self) -> Option<T>;
}
