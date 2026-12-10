//! Common counters and measurement boundary for all three tracing builds.

use crate::sync::UPSafeCell;
use crate::task::TaskControlBlock;
use crate::timer::get_time;
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};

const PREFIX: usize = 32;
static ACTIVE: AtomicBool = AtomicBool::new(false);
static MEASUREMENT: UPSafeCell<Option<Run>> = unsafe { UPSafeCell::new(None) };

struct Run {
    owner: usize,
    mode: usize,
    start: usize,
    created: usize,
    reaped: usize,
    dispatches: usize,
    preemptions: usize,
    yields: usize,
    outside_dispatches: usize,
    outside_preemptions: usize,
    prefix: [usize; PREFIX],
    order: u64,
}

pub(crate) fn child(parent: usize) -> usize {
    if !ACTIVE.load(Relaxed) {
        return 0;
    }
    match MEASUREMENT.exclusive_access().as_mut() {
        Some(run) if run.owner == parent => {
            run.created += 1;
            run.created
        }
        _ => 0,
    }
}

pub(crate) fn dispatch(worker: usize) {
    if !ACTIVE.load(Relaxed) {
        return;
    }
    let mut measurement = MEASUREMENT.exclusive_access();
    let run = measurement.as_mut().unwrap();
    if worker == 0 {
        run.outside_dispatches += 1;
        return;
    }
    if run.dispatches < PREFIX {
        run.prefix[run.dispatches] = worker;
    }
    run.dispatches += 1;
    run.order = (run.order ^ worker as u64).wrapping_mul(0x100000001b3);
}

pub(crate) fn preempt(worker: usize) {
    if ACTIVE.load(Relaxed) {
        let mut measurement = MEASUREMENT.exclusive_access();
        let run = measurement.as_mut().unwrap();
        if worker == 0 {
            run.outside_preemptions += 1;
        } else {
            run.preemptions += 1;
        }
    }
}

pub(crate) fn yielded(worker: usize) {
    if worker != 0 && ACTIVE.load(Relaxed) {
        MEASUREMENT.exclusive_access().as_mut().unwrap().yields += 1;
    }
}

pub(crate) fn reap(worker: usize) {
    if worker != 0 && ACTIVE.load(Relaxed) {
        MEASUREMENT.exclusive_access().as_mut().unwrap().reaped += 1;
    }
}

pub(crate) fn control(task: &TaskControlBlock, operation: usize, argument: usize) -> isize {
    let now = get_time();
    let mut measurement = MEASUREMENT.exclusive_access();
    let owner = task.getpid();
    match operation {
        0 if measurement.is_none()
            && ((!cfg!(feature = "trace") && argument == 0)
                || (cfg!(feature = "trace") && matches!(argument, 1 | 2))) =>
        {
            #[cfg(feature = "trace")]
            {
                let operation = usize::from(argument == 1);
                let capacity = if argument == 2 { 8192 } else { 0 };
                if crate::trace::control(task.trace.id, operation, capacity) != 0 {
                    return -1;
                }
            }
            *measurement = Some(Run {
                owner,
                mode: argument,
                start: 0,
                created: 0,
                reaped: 0,
                dispatches: 0,
                preemptions: 0,
                yields: 0,
                outside_dispatches: 0,
                outside_preemptions: 0,
                prefix: [0; PREFIX],
                order: 0xcbf29ce484222325,
            });
            ACTIVE.store(true, Relaxed);
            measurement.as_mut().unwrap().start = get_time();
            0
        }
        1 if argument == 0
            && measurement.as_ref().is_some_and(|run| {
                run.owner == owner && run.created > 0 && run.created == run.reaped
            }) =>
        {
            ACTIVE.store(false, Relaxed);
            let run = measurement.take().unwrap();
            drop(measurement);
            println!(
                "[benchmark] MEASURE hz={} begin={} end={} mode={} created={} reaped={} dispatches={} preemptions={} yields={} outside_dispatches={} outside_preemptions={} order={:016x}",
                crate::device_tree::clock_freq(),
                run.start,
                now,
                run.mode,
                run.created,
                run.reaped,
                run.dispatches,
                run.preemptions,
                run.yields,
                run.outside_dispatches,
                run.outside_preemptions,
                run.order
            );
            print!("[benchmark] ORDER");
            for worker in &run.prefix[..run.dispatches.min(PREFIX)] {
                print!(" {}", worker);
            }
            println!("");
            #[cfg(feature = "trace")]
            {
                assert_eq!(crate::trace::control(task.trace.id, 2, 0), 0);
                assert_eq!(crate::trace::control(task.trace.id, 3, 0), 0);
            }
            0
        }
        _ => -1,
    }
}
