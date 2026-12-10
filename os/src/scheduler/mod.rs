//! Policy for choosing among runnable tasks.

#[cfg(feature = "mlfq-accounting-test")]
mod experiment;
#[cfg(feature = "mlfq")]
mod mlfq;
#[cfg(not(feature = "mlfq"))]
mod round_robin;

#[cfg(feature = "mlfq-accounting-test")]
pub(crate) use experiment::AccountingRun;
#[cfg(feature = "mlfq")]
pub(crate) use mlfq::Mlfq;
#[cfg(not(feature = "mlfq"))]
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
/// entry represents one ready task. A successful dequeue starts a dispatch.
/// Each dispatch ends with a re-enqueue or `on_exit` before another dequeue.
pub(crate) trait SchedulingPolicy<T> {
    const NAME: &'static str;

    fn enqueue(&mut self, task: T, reason: ReadyReason);
    fn dequeue(&mut self) -> Option<T>;

    /// Charge a timer tick to the running task and report whether to preempt.
    fn on_timer_tick(&mut self) -> bool;

    /// End the current dispatch for an exiting task.
    fn on_exit(&mut self);
}
