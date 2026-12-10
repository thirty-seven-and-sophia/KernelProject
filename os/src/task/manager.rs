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
    static ref SCHEDULER: UPSafeCell<TaskScheduler> = {
        #[cfg(feature = "mlfq-runtime")]
        let policy = TaskScheduler::new(crate::timer::tick_units());
        #[cfg(not(feature = "mlfq-runtime"))]
        let policy = TaskScheduler::new();
        unsafe { UPSafeCell::new(policy) }
    };
}

/// Enqueue a newly created task in the ready queue.
pub fn add_task(task: Arc<TaskControlBlock>) {
    enqueue_task(task, ReadyReason::New);
}

pub(super) fn enqueue_task(task: Arc<TaskControlBlock>, reason: ReadyReason) {
    let mut scheduler = SCHEDULER.exclusive_access();
    #[cfg(any(feature = "mlfq-accounting-test", feature = "mlfq-runtime"))]
    if !matches!(reason, ReadyReason::New) {
        scheduler.account_running(crate::timer::get_time());
    }
    scheduler.enqueue(task, reason);
}

/// Remove the next ready task for dispatch.
pub fn fetch_task() -> Option<Arc<TaskControlBlock>> {
    SCHEDULER.exclusive_access().dequeue()
}

pub(super) fn on_timer_tick() -> bool {
    let mut scheduler = SCHEDULER.exclusive_access();
    #[cfg(any(feature = "mlfq-accounting-test", feature = "mlfq-runtime"))]
    scheduler.account_running(crate::timer::get_time());
    scheduler.on_timer_tick()
}

pub(super) fn on_exit() {
    let mut scheduler = SCHEDULER.exclusive_access();
    #[cfg(any(feature = "mlfq-accounting-test", feature = "mlfq-runtime"))]
    scheduler.account_running(crate::timer::get_time());
    scheduler.on_exit();
}

#[cfg(any(feature = "mlfq-accounting-test", feature = "mlfq-runtime"))]
pub(super) fn start_running() {
    SCHEDULER
        .exclusive_access()
        .start_running(crate::timer::get_time());
}

#[cfg(feature = "mlfq-accounting-test")]
pub(crate) fn begin_accounting_experiment(owner: usize) -> bool {
    SCHEDULER.exclusive_access().begin_experiment(owner)
}

#[cfg(feature = "mlfq-accounting-test")]
pub(crate) fn enqueue_accounting_worker(task: Arc<TaskControlBlock>, slot: usize) {
    SCHEDULER
        .exclusive_access()
        .enqueue_experiment_worker(task, slot);
}

#[cfg(feature = "mlfq-accounting-test")]
pub(crate) fn take_accounting_experiment(
    owner: usize,
) -> Option<[crate::scheduler::AccountingRun; 2]> {
    SCHEDULER.exclusive_access().take_experiment(owner)
}

#[cfg(all(feature = "mlfq-test", not(feature = "mlfq-runtime")))]
pub(crate) fn scheduler_test_snapshot() -> isize {
    SCHEDULER.exclusive_access().test_snapshot()
}
