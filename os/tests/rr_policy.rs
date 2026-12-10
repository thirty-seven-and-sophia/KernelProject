//! Host tests of the kernel's no_std queue policy. Run with rustc --test.

extern crate alloc;

#[path = "../src/scheduler/mod.rs"]
mod scheduler;

use scheduler::{ReadyReason, RoundRobin, SchedulingPolicy};

#[test]
fn dispatches_new_tasks_in_arrival_order() {
    let mut queue = RoundRobin::new();
    for task in [1, 2, 3] {
        queue.enqueue(task, ReadyReason::New, 0);
    }
    assert_eq!(queue.dequeue(0), Some(1));
    assert_eq!(queue.dequeue(0), Some(2));
    assert_eq!(queue.dequeue(0), Some(3));
    assert_eq!(queue.dequeue(0), None);
}

#[test]
fn yield_and_preemption_return_tasks_to_the_tail() {
    let mut queue = RoundRobin::new();
    queue.enqueue(1, ReadyReason::New, 0);
    queue.enqueue(2, ReadyReason::New, 0);

    let dispatched = queue.dequeue(0).unwrap();
    assert_eq!(dispatched, 1);
    queue.enqueue(dispatched, ReadyReason::Yielded, 0);
    queue.enqueue(3, ReadyReason::New, 0);

    let dispatched = queue.dequeue(0).unwrap();
    assert_eq!(dispatched, 2);
    queue.enqueue(dispatched, ReadyReason::Preempted, 0);
    assert_eq!(queue.dequeue(0), Some(1));
    assert_eq!(queue.dequeue(0), Some(3));
    assert_eq!(queue.dequeue(0), Some(2));
    assert_eq!(queue.dequeue(0), None);
}

#[test]
fn an_empty_queue_can_dispatch_a_single_task_again_after_yield() {
    let mut queue = RoundRobin::new();
    assert_eq!(queue.dequeue(0), None);
    queue.enqueue(1, ReadyReason::New, 0);
    let dispatched = queue.dequeue(0).unwrap();
    assert_eq!(dispatched, 1);
    queue.enqueue(dispatched, ReadyReason::Yielded, 0);
    assert_eq!(queue.dequeue(0), Some(1));
    assert_eq!(queue.dequeue(0), None);
}

#[test]
fn each_timer_tick_preempts_and_exit_preserves_ready_tasks() {
    let mut queue = RoundRobin::new();
    assert_eq!(RoundRobin::<i32>::NAME, "rr");
    queue.enqueue(1, ReadyReason::New, 0);
    queue.enqueue(2, ReadyReason::New, 0);
    assert_eq!(queue.dequeue(0), Some(1));
    assert!(queue.on_timer_tick(0));
    queue.on_exit();
    assert_eq!(queue.dequeue(0), Some(2));
    queue.on_exit();
    assert_eq!(queue.dequeue(0), None);
}
