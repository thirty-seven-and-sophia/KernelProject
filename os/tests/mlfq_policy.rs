//! Host tests. Compile with the mlfq and mlfq-test cfg features.

extern crate alloc;

#[path = "../src/scheduler/mod.rs"]
mod scheduler;

use scheduler::{Mlfq, ReadyReason, SchedulingPolicy};

fn position(queue: &Mlfq<u8>) -> (isize, isize) {
    let snapshot = queue.test_snapshot();
    (snapshot & 3, (snapshot >> 2) & 7)
}

fn exhaust(queue: &mut Mlfq<u8>, task: u8, ticks: u8) {
    for _ in 1..ticks {
        assert!(!queue.on_timer_tick(0));
    }
    assert!(queue.on_timer_tick(0));
    queue.enqueue(task, ReadyReason::Preempted, 0);
}

#[test]
fn empty_queue_and_exit() {
    let mut queue = Mlfq::new();
    assert_eq!(Mlfq::<u8>::NAME, "mlfq-test");
    assert_eq!(queue.dequeue(0), None);
    queue.enqueue(1, ReadyReason::New, 0);
    assert_eq!(queue.dequeue(0), Some(1));
    queue.on_exit();
    assert_eq!(queue.dequeue(0), None);
}

#[test]
fn new_tasks_start_at_q0_in_arrival_order() {
    let mut queue = Mlfq::new();
    for task in [1, 2, 3] {
        queue.enqueue(task, ReadyReason::New, 0);
    }
    for task in [1, 2, 3] {
        assert_eq!(queue.dequeue(0), Some(task));
        assert_eq!(position(&queue), (0, 1));
        queue.on_exit();
    }
    assert_eq!(queue.dequeue(0), None);
}

#[test]
fn quanta_demote_and_lowest_level_rotates() {
    let mut queue = Mlfq::new();
    queue.enqueue(1, ReadyReason::New, 0);
    queue.enqueue(2, ReadyReason::New, 0);
    for (level, ticks) in [(0, 1), (1, 2), (2, 4)] {
        for task in [1, 2] {
            assert_eq!(queue.dequeue(0), Some(task));
            assert_eq!(position(&queue), (level, ticks.into()));
            exhaust(&mut queue, task, ticks);
        }
    }
    for task in [1, 2] {
        assert_eq!(queue.dequeue(0), Some(task));
        assert_eq!(position(&queue), (2, 4));
        assert_eq!((queue.test_snapshot() >> 5) & 7, 7);
        queue.on_exit();
    }
    assert_eq!(queue.dequeue(0), None);
}

#[test]
fn a_higher_queue_preempts_at_the_next_tick_and_keeps_the_unused_budget() {
    let mut queue = Mlfq::new();
    queue.enqueue(1, ReadyReason::New, 0);
    queue.enqueue(2, ReadyReason::New, 0);
    for task in [1, 2] {
        assert_eq!(queue.dequeue(0), Some(task));
        exhaust(&mut queue, task, 1);
    }
    assert_eq!(queue.dequeue(0), Some(1));
    queue.enqueue(3, ReadyReason::New, 0);
    assert!(queue.on_timer_tick(0));
    assert_eq!(position(&queue), (1, 1));
    queue.enqueue(1, ReadyReason::Preempted, 0);
    assert_eq!(queue.dequeue(0), Some(3));
    assert_eq!(position(&queue), (0, 1));
    queue.on_exit();
    assert_eq!(queue.dequeue(0), Some(1));
    assert_eq!(position(&queue), (1, 1));
    exhaust(&mut queue, 1, 1);
    assert_eq!(queue.dequeue(0), Some(2));
    queue.on_exit();
    assert_eq!(queue.dequeue(0), Some(1));
    assert_eq!(position(&queue), (2, 4));
    queue.on_exit();
    assert_eq!(queue.dequeue(0), None);
}

#[test]
fn yield_rotates_within_level_without_refilling_the_slice() {
    let mut queue = Mlfq::new();
    queue.enqueue(1, ReadyReason::New, 0);
    queue.enqueue(2, ReadyReason::New, 0);
    assert_eq!(queue.dequeue(0), Some(1));
    queue.enqueue(1, ReadyReason::Yielded, 0);
    for task in [2, 1] {
        assert_eq!(queue.dequeue(0), Some(task));
        assert_eq!(position(&queue), (0, 1));
        exhaust(&mut queue, task, 1);
    }
    assert_eq!(queue.dequeue(0), Some(2));
    assert!(!queue.on_timer_tick(0));
    queue.enqueue(2, ReadyReason::Yielded, 0);
    assert_eq!(queue.dequeue(0), Some(1));
    assert_eq!(position(&queue), (1, 2));
    queue.on_exit();
    assert_eq!(queue.dequeue(0), Some(2));
    assert_eq!(position(&queue), (1, 1));
    exhaust(&mut queue, 2, 1);
    assert_eq!(queue.dequeue(0), Some(2));
    assert_eq!(position(&queue), (2, 4));
    queue.on_exit();
    assert_eq!(queue.dequeue(0), None);
}
