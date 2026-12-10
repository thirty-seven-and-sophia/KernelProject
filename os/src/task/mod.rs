// Process lifecycle adapted from rCore-Tutorial-v3 ch6, os/src/task/mod.rs (GPL-3.0).
//! Task management implementation
//!
//! Everything about task management, like starting and switching tasks is
//! implemented here.
//!
//! The ready queue delegates task selection to the configured scheduling policy.
//!
//! A single global instance of [`Processor`] called `PROCESSOR` monitors running
//! task(s) for each core.
//!
//! A single global instance of [`PidAllocator`] called `PID_ALLOCATOR` allocates
//! pid for user apps.
//!
//! Be careful when you see `__switch` ASM function in `switch.S`. Control flow around this function
//! might not be what you expect.
mod context;
mod manager;
mod pid;
mod processor;
mod switch;
#[allow(clippy::module_inception)]
#[allow(rustdoc::private_intra_doc_links)]
mod task;

use crate::fs::{OpenFlags, open_file};
use crate::sbi::shutdown;
use crate::scheduler::ReadyReason;
use alloc::sync::Arc;
pub use context::TaskContext;
use lazy_static::*;
pub(crate) use manager::SCHEDULER_NAME;
use manager::enqueue_task;
#[cfg(all(feature = "mlfq-test", not(feature = "mlfq-runtime")))]
pub(crate) use manager::scheduler_test_snapshot;
pub use manager::{add_task, fetch_task};
#[cfg(feature = "mlfq-accounting-test")]
pub(crate) use manager::{
    begin_accounting_experiment, enqueue_accounting_worker, take_accounting_experiment,
};
#[cfg(feature = "mlfq-starvation-test")]
pub(crate) use manager::{
    enqueue_starvation, starvation_command, starvation_reap, take_starvation,
};
use switch::__switch;
pub(crate) use task::TaskControlBlock;
use task::TaskStatus;

pub use pid::{KernelStack, PidAllocator, PidHandle, pid_alloc};
pub use processor::{
    Processor, current_task, current_trap_cx, current_user_token, run_tasks, schedule,
    take_current_task,
};
/// Yield the running task and let the scheduler select the next ready task.
pub fn suspend_current_and_run_next() {
    return_current_to_ready_queue(ReadyReason::Yielded, false);
}

pub(crate) fn poll_current_and_run_next() {
    return_current_to_ready_queue(ReadyReason::Yielded, true);
}

/// Charge a tick and requeue the current task if the policy requests it.
pub(crate) fn on_timer_tick() {
    if manager::on_timer_tick() {
        return_current_to_ready_queue(ReadyReason::Preempted, false);
    }
}

fn return_current_to_ready_queue(reason: ReadyReason, polling: bool) {
    // There must be an application running.
    let task = take_current_task().unwrap();

    // ---- access current TCB exclusively
    let mut task_inner = task.inner_exclusive_access();
    let task_cx_ptr = &mut task_inner.task_cx as *mut TaskContext;
    // Change status to Ready
    task_inner.task_status = TaskStatus::Ready;
    drop(task_inner);
    // ---- release current PCB

    // push back to ready queue.
    enqueue_task(task, reason, polling);
    // jump to scheduling cycle
    schedule(task_cx_ptr);
}

/// pid of usertests app in make run TEST=1
pub const IDLE_PID: usize = 1;

/// Exit the current 'Running' task and run the next task in task list.
pub fn exit_current_and_run_next(exit_code: i32) {
    // take from Processor
    let task = take_current_task().unwrap();

    let pid = task.getpid();
    if pid == IDLE_PID {
        easy_fs::block_cache_sync_all();
        println!(
            "[kernel] Idle process exit with exit_code {} ...",
            exit_code
        );
        if exit_code != 0 {
            //crate::sbi::shutdown(255); //255 == -1 for err hint
            shutdown(true)
        } else {
            //crate::sbi::shutdown(0); //0 for success hint
            shutdown(false)
        }
    }

    manager::on_exit(
        #[cfg(feature = "trace")]
        &task,
        #[cfg(feature = "trace")]
        exit_code,
    );

    // **** access current TCB exclusively
    let mut inner = task.inner_exclusive_access();
    // Change status to Zombie
    inner.task_status = TaskStatus::Zombie;
    // Record exit code
    inner.exit_code = exit_code;
    // do not move to its parent but under initproc

    // ++++++ access initproc TCB exclusively
    {
        let mut initproc_inner = INITPROC.inner_exclusive_access();
        for child in inner.children.iter() {
            child.inner_exclusive_access().parent = Some(Arc::downgrade(&INITPROC));
            initproc_inner.children.push(child.clone());
        }
    }
    // ++++++ release parent PCB

    inner.children.clear();
    inner.fd_table.clear();
    // deallocate user space
    inner.memory_set.recycle_data_pages();
    drop(inner);
    // **** release current PCB
    // drop task manually to maintain rc correctly
    drop(task);
    // we do not have to save task context
    let mut _unused = TaskContext::zero_init();
    schedule(&mut _unused as *mut _);
}

lazy_static! {
    ///Globle process that init user shell
    pub static ref INITPROC: Arc<TaskControlBlock> = Arc::new({
        let inode = open_file("initproc", OpenFlags::RDONLY).unwrap();
        let v = inode.read_all();
        TaskControlBlock::new(v.as_slice())
    });
}
///Add init process to the manager
pub fn add_initproc() {
    add_task(INITPROC.clone());
}
