// Adapted from rCore-Tutorial-v3 ch6, os/src/task/manager.rs (GPL-3.0).
//! Connects the task layer to the single-core ready-queue policy.

use super::TaskControlBlock;
#[cfg(feature = "mlfq")]
use crate::scheduler::Mlfq as ActivePolicy;
#[cfg(not(feature = "mlfq"))]
use crate::scheduler::RoundRobin as ActivePolicy;
use crate::scheduler::{ReadyReason, SchedulingPolicy};
use crate::sync::UPSafeCell;
use alloc::sync::Arc;
use lazy_static::lazy_static;

type TaskScheduler = ActivePolicy<Arc<TaskControlBlock>>;

pub(crate) const SCHEDULER_NAME: &str = TaskScheduler::NAME;

lazy_static! {
    static ref SCHEDULER: UPSafeCell<TaskScheduler> =
        unsafe { UPSafeCell::new(TaskScheduler::new()) };
}

/// Enqueue a newly created task in the ready queue.
pub fn add_task(task: Arc<TaskControlBlock>) {
    enqueue_task(task, ReadyReason::New);
}

pub(super) fn enqueue_task(task: Arc<TaskControlBlock>, reason: ReadyReason) {
    SCHEDULER.exclusive_access().enqueue(task, reason);
}

/// Remove the next ready task for dispatch.
pub fn fetch_task() -> Option<Arc<TaskControlBlock>> {
    SCHEDULER.exclusive_access().dequeue()
}

pub(super) fn on_timer_tick() -> bool {
    SCHEDULER.exclusive_access().on_timer_tick()
}

pub(super) fn on_exit() {
    SCHEDULER.exclusive_access().on_exit();
}

#[cfg(feature = "mlfq-test")]
pub(crate) fn scheduler_test_snapshot() -> isize {
    SCHEDULER.exclusive_access().test_snapshot()
}
