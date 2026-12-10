//! Deterministic MLFQ tests using an injected counter (100 units per tick).

extern crate alloc;

#[path = "../src/scheduler/mod.rs"]
mod scheduler;

use scheduler::{Mlfq, ReadyReason, SchedulingPolicy};

fn dispatch(queue: &mut Mlfq<u8>, expected: u8, now: usize) {
    assert_eq!(queue.dequeue(now), Some(expected));
    queue.start_running(now);
}

fn requeue(queue: &mut Mlfq<u8>, task: u8, now: usize, reason: ReadyReason) {
    queue.account_running(now);
    queue.enqueue(task, reason, now);
}

fn tick(queue: &mut Mlfq<u8>, now: usize) -> bool {
    queue.account_running(now);
    queue.on_timer_tick(now)
}

fn exit(queue: &mut Mlfq<u8>, now: usize) {
    queue.account_running(now);
    queue.on_exit();
}

#[test]
fn sub_tick_yields_accumulate_and_demote_at_quota() {
    let mut queue = Mlfq::new(100);
    assert_eq!(Mlfq::<u8>::NAME, "mlfq-runtime");
    queue.enqueue(1, ReadyReason::New, 0);
    dispatch(&mut queue, 1, 0);
    requeue(&mut queue, 1, 35, ReadyReason::Yielded);
    dispatch(&mut queue, 1, 100);
    requeue(&mut queue, 1, 135, ReadyReason::Yielded);
    dispatch(&mut queue, 1, 200);
    requeue(&mut queue, 1, 230, ReadyReason::Yielded);

    queue.enqueue(2, ReadyReason::New, 0);
    dispatch(&mut queue, 2, 231);
    exit(&mut queue, 232);
    dispatch(&mut queue, 1, 240);
    assert!(!tick(&mut queue, 439));
    assert!(tick(&mut queue, 440));
}

#[test]
fn waiting_and_a_different_dispatch_are_excluded() {
    let mut queue = Mlfq::new(100);
    queue.enqueue(1, ReadyReason::New, 0);
    dispatch(&mut queue, 1, 10);
    queue.enqueue(2, ReadyReason::New, 0);
    requeue(&mut queue, 1, 33, ReadyReason::Yielded);

    dispatch(&mut queue, 2, 10_000);
    assert!(!tick(&mut queue, 10_099));
    exit(&mut queue, 10_105);
    dispatch(&mut queue, 1, 1_000_000);
    assert!(!tick(&mut queue, 1_000_076));
    assert!(tick(&mut queue, 1_000_077));
}

#[test]
fn tick_and_immediate_yield_do_not_charge_an_interval_twice() {
    let mut queue = Mlfq::new(100);
    queue.enqueue(1, ReadyReason::New, 0);
    dispatch(&mut queue, 1, 100);
    assert!(!tick(&mut queue, 140));
    requeue(&mut queue, 1, 140, ReadyReason::Yielded);
    dispatch(&mut queue, 1, 500);
    assert!(!tick(&mut queue, 559));
    assert!(tick(&mut queue, 560));
}

#[test]
fn early_priority_preemption_retains_only_the_unused_budget() {
    let mut queue = Mlfq::new(100);
    queue.enqueue(1, ReadyReason::New, 0);
    dispatch(&mut queue, 1, 0);
    assert!(tick(&mut queue, 100));
    requeue(&mut queue, 1, 101, ReadyReason::Preempted);
    dispatch(&mut queue, 1, 200);
    assert!(!tick(&mut queue, 245));
    queue.enqueue(2, ReadyReason::New, 0);
    assert!(tick(&mut queue, 260));
    requeue(&mut queue, 1, 261, ReadyReason::Preempted);

    dispatch(&mut queue, 2, 500);
    exit(&mut queue, 550);
    dispatch(&mut queue, 1, 600);
    assert!(!tick(&mut queue, 738));
    assert!(tick(&mut queue, 739));
    requeue(&mut queue, 1, 740, ReadyReason::Preempted);
    dispatch(&mut queue, 1, 800);
    assert!(!tick(&mut queue, 1199));
    assert!(tick(&mut queue, 1200));
}

#[test]
fn exit_clears_the_dispatch_before_a_new_task_starts() {
    let mut queue = Mlfq::new(100);
    queue.enqueue(1, ReadyReason::New, 0);
    dispatch(&mut queue, 1, 10);
    exit(&mut queue, 215);
    assert_eq!(queue.dequeue(0), None);
    queue.enqueue(2, ReadyReason::New, 0);
    dispatch(&mut queue, 2, 10_000);
    assert!(!tick(&mut queue, 10_099));
    assert!(tick(&mut queue, 10_100));
}
