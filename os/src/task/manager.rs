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
        #[cfg(all(feature = "mlfq-runtime", not(feature = "mlfq-aging")))]
        let policy = TaskScheduler::new(crate::timer::tick_units());
        #[cfg(feature = "mlfq-aging")]
        let policy = {
            let milliseconds = option_env!("KERNEL_AGING_MS")
                .unwrap_or("200")
                .parse()
                .expect("invalid AGING_MS");
            let units = crate::scheduler::milliseconds_to_units(
                milliseconds,
                crate::device_tree::clock_freq(),
            )
            .expect("AGING_MS is out of range");
            TaskScheduler::new(crate::timer::tick_units(), units)
        };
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
    let now = if cfg!(any(
        feature = "mlfq-aging",
        feature = "mlfq-starvation-test"
    )) || (cfg!(any(
        feature = "mlfq-accounting-test",
        feature = "mlfq-runtime"
    )) && !matches!(reason, ReadyReason::New))
    {
        crate::timer::get_time()
    } else {
        0
    };
    #[cfg(any(feature = "mlfq-accounting-test", feature = "mlfq-runtime"))]
    if !matches!(reason, ReadyReason::New) {
        scheduler.account_running(now);
    }
    scheduler.enqueue(task, reason, now);
}

/// Remove the next ready task for dispatch.
pub fn fetch_task() -> Option<Arc<TaskControlBlock>> {
    let now = if cfg!(any(
        feature = "mlfq-aging",
        feature = "mlfq-starvation-test"
    )) {
        crate::timer::get_time()
    } else {
        0
    };
    SCHEDULER.exclusive_access().dequeue(now)
}

pub(super) fn on_timer_tick() -> bool {
    let mut scheduler = SCHEDULER.exclusive_access();
    let now = if cfg!(any(
        feature = "mlfq-accounting-test",
        feature = "mlfq-runtime"
    )) {
        crate::timer::get_time()
    } else {
        0
    };
    #[cfg(any(feature = "mlfq-accounting-test", feature = "mlfq-runtime"))]
    scheduler.account_running(now);
    scheduler.on_timer_tick(now)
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
        .enqueue_experiment_worker(task, slot, crate::timer::get_time());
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

#[cfg(feature = "mlfq-starvation-test")]
pub(crate) fn starvation_command(op: usize, owner: usize, value: usize) -> isize {
    let mut policy = SCHEDULER.exclusive_access();
    match op {
        0 => isize::from(policy.begin_starvation(owner)),
        1 => policy.starvation_progress(value),
        2 => policy.launch_starvation(owner, value, crate::timer::get_time()),
        3 => isize::from(policy.can_spawn_foreground()),
        _ => -1,
    }
}

#[cfg(feature = "mlfq-starvation-test")]
pub(crate) fn enqueue_starvation(
    task: Arc<TaskControlBlock>,
    role: crate::scheduler::starvation::Role,
) {
    let pid = task.getpid();
    SCHEDULER
        .exclusive_access()
        .enqueue_starvation(task, role, pid, crate::timer::get_time());
}

#[cfg(feature = "mlfq-starvation-test")]
pub(crate) fn take_starvation(
    owner: usize,
) -> Result<
    (
        crate::scheduler::starvation::Report,
        crate::scheduler::starvation::Foreground,
    ),
    isize,
> {
    SCHEDULER.exclusive_access().take_starvation(owner)
}

#[cfg(feature = "mlfq-starvation-test")]
pub(crate) fn starvation_reap(pid: usize, exit_code: i32) {
    SCHEDULER.exclusive_access().starvation_reap(pid, exit_code);
}
