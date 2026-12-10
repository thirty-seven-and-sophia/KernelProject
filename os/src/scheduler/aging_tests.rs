use crate::scheduler::{Mlfq, ReadyReason, SchedulingPolicy};

fn new_policy() -> Mlfq<u8> {
    assert_eq!(Mlfq::<u8>::NAME, "mlfq-aging");
    Mlfq::new(10, 200)
}

fn run(policy: &mut Mlfq<u8>, task: u8, now: usize) {
    assert_eq!(policy.dequeue(now), Some(task));
    policy.start_running(now);
}

fn exhaust(policy: &mut Mlfq<u8>, task: u8, now: usize) {
    policy.account_running(now);
    assert!(policy.on_timer_tick(now));
    policy.enqueue(task, ReadyReason::Preempted, now);
}

fn q1() -> Mlfq<u8> {
    let mut policy = new_policy();
    policy.enqueue(1, ReadyReason::New, 0);
    run(&mut policy, 1, 0);
    exhaust(&mut policy, 1, 10);
    policy
}

#[test]
fn below_threshold_stays_in_q1() {
    let mut policy = q1();
    policy.check_aging(209);
    assert_eq!(policy.ready[1][0].slice.wait.current(209), 199);
    assert!(policy.ready[0].is_empty());
}

#[test]
fn exact_and_over_threshold_promote_with_continuous_wait() {
    for now in [210, 213] {
        let mut policy = q1();
        run(&mut policy, 1, now);
        let slice = policy.running.as_ref().unwrap();
        assert_eq!(
            (slice.level, slice.remaining, slice.wait.promotions),
            (0, 10, 1)
        );
        assert_eq!(
            (
                slice.wait.total,
                slice.wait.maximum,
                slice.wait.current(now)
            ),
            (now - 10, now - 10, 0)
        );
        assert_eq!(slice.wait.cpu, 10);
    }
}

#[test]
fn original_q0_then_q2_and_q1_preserve_queue_order_without_duplicates() {
    let mut policy = q1();
    run(&mut policy, 1, 10);
    exhaust(&mut policy, 1, 30);
    for (task, start) in [(2, 31), (3, 42)] {
        policy.enqueue(task, ReadyReason::New, start);
        run(&mut policy, task, start);
        exhaust(&mut policy, task, start + 10);
    }
    policy.enqueue(4, ReadyReason::New, 250);
    for task in [4, 1, 2, 3] {
        run(&mut policy, task, 260);
        policy.on_exit();
    }
    assert_eq!(policy.dequeue(280), None);
}

#[test]
fn q0_checks_do_not_refill_partially_used_runtime_budget() {
    let mut policy = new_policy();
    policy.enqueue(1, ReadyReason::New, 0);
    run(&mut policy, 1, 0);
    policy.account_running(4);
    policy.enqueue(1, ReadyReason::Yielded, 4);
    policy.check_aging(250);
    run(&mut policy, 1, 500);
    policy.account_running(505);
    assert!(!policy.on_timer_tick(505));
    policy.account_running(506);
    assert!(policy.on_timer_tick(506));
}

#[test]
fn running_and_multiple_queue_residences_are_disjoint() {
    let mut policy = new_policy();
    policy.enqueue(1, ReadyReason::New, 1);
    run(&mut policy, 1, 20);
    policy.account_running(25);
    policy.enqueue(1, ReadyReason::Yielded, 25);
    run(&mut policy, 1, 32);
    policy.account_running(35);
    let wait = &policy.running.as_ref().unwrap().wait;
    assert_eq!(
        (wait.total, wait.maximum, wait.current(35), wait.cpu),
        (26, 19, 0, 8)
    );
}

#[test]
fn blocked_interval_between_ready_episodes_is_excluded() {
    // The kernel currently polls. Exercise ready membership independently of
    // whether the gap is spent running or blocked.
    let mut wait = super::ReadyTime::default();
    wait.enter(10);
    assert_eq!(wait.leave(25), 15);
    assert_eq!(wait.current(2_000), 0);
    wait.enter(2_000);
    assert_eq!(wait.leave(2_007), 7);
    assert_eq!((wait.total, wait.maximum), (22, 15));
}

#[test]
fn aging_checks_during_ticks_with_a_continuously_running_task() {
    let mut policy = q1();
    policy.enqueue(2, ReadyReason::New, 11);
    run(&mut policy, 2, 11);
    policy.account_running(211);
    assert!(policy.on_timer_tick(211));
    assert_eq!(policy.ready[0][0].task, 1);
    policy.on_exit();
    run(&mut policy, 1, 211);
    policy.on_exit();
    policy.check_aging(500);
    assert_eq!(policy.dequeue(500), None);
}

#[test]
fn converts_fractional_clock_units_and_handles_counter_wrap() {
    let convert = super::super::milliseconds_to_units;
    assert_eq!(convert(200, 10_000_000), Some(2_000_000));
    assert_eq!(convert(1, 1001), Some(2));
    assert_eq!(convert(0, 10_000_000), None);
    assert_eq!(convert(usize::MAX, usize::MAX), None);
    let mut wait = super::ReadyTime::default();
    wait.enter(usize::MAX - 4);
    assert_eq!(wait.leave(5), 10);
}
