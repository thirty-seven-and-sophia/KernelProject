// Adapted from rCore-Tutorial-v3 ch6, os/src/task/manager.rs (GPL-3.0).
//! Connects the task layer to the single-core ready-queue policy.

use super::TaskControlBlock;
use crate::scheduler::{ReadyReason, RoundRobin, SchedulingPolicy};
use crate::sync::UPSafeCell;
use alloc::sync::Arc;
use lazy_static::lazy_static;

lazy_static! {
    static ref READY_QUEUE: UPSafeCell<RoundRobin<Arc<TaskControlBlock>>> =
        unsafe { UPSafeCell::new(RoundRobin::new()) };
}

/// Enqueue a newly created task in the ready queue.
pub fn add_task(task: Arc<TaskControlBlock>) {
    enqueue_task(task, ReadyReason::New);
}

pub(super) fn enqueue_task(task: Arc<TaskControlBlock>, reason: ReadyReason) {
    READY_QUEUE.exclusive_access().enqueue(task, reason);
}

/// Remove the next ready task for dispatch.
pub fn fetch_task() -> Option<Arc<TaskControlBlock>> {
    READY_QUEUE.exclusive_access().dequeue()
}
