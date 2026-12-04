#[macro_use]
mod macros;
mod body;
mod storage;

use storage::{LayoutLimit, Slot};

counter_flow!(review: i64, overflow = ask, undo = entry);
counter_flow!(ask_only: i64, overflow = ask, undo = discard);
counter_flow!(audit: u64, overflow = stop, undo = entry);
counter_flow!(strict: u64, overflow = stop, undo = discard);

fn main() {
    let bytes = || b"{  }".to_vec();
    let fail = |_: ()| -> Result<Vec<u8>, &'static str> { Err("render") };
    assert_eq!(body::prefer(bytes(), Some(()), fail), body::Body::Original(bytes()));
    assert_eq!(body::diagnose(bytes(), Some(()), fail),
        Err(body::Stopped::Declined { original: bytes(), reason: "render" }));
    assert_eq!(body::require_attempt(bytes(), Some(()), fail), Ok(body::Body::Original(bytes())));
    assert_eq!(body::require_render(bytes(), None, fail), Err(body::Stopped::Missing(bytes())));

    let mut built_tail = false;
    let refusal = run_in!(review, allocator = LayoutLimit(1), initial = 7_i64, deltas = {
        built_tail = true;
        vec![1]
    }).err().expect("layout exceeds limit");
    assert_eq!(refusal.value, 7);
    assert!(!built_tail);
    drop(refusal.reason);

    let slot = Slot::try_new_in(i64::MAX - 3, LayoutLimit(64)).unwrap();
    let address = slot.value() as *const i64;
    let (word, vacant) = slot_policy!(slot, value = keep, allocation = keep);
    let slot = vacant.fill(word);
    assert_eq!(slot.value() as *const i64, address);

    let review::Step::Waiting(ticket) = review::start(slot, vec![2, 2, 1]) else {
        panic!("expected overflow on the second addition");
    };
    assert_eq!((ticket.state.value(), ticket.state.delta), (i64::MAX - 1, 2));
    let review::Step::Done(slot) = ticket.resume_wrapping() else {
        panic!("saved suffix should fit");
    };
    assert_eq!(*slot.value(), i64::MIN + 1);
    assert_eq!(slot.value() as *const i64, address);

    // Independent execution: spend this ticket on rollback.
    let slot = slot_policy!(slot, value = release, allocation = keep).fill(i64::MAX - 3);
    let review::Step::Waiting(ticket) = review::start(slot, vec![2, 2, 1]) else {
        panic!("expected a fresh decision");
    };
    let slot = ticket.state.rollback();
    assert_eq!(*slot.value(), i64::MAX - 3);
    assert_eq!(slot.value() as *const i64, address);
    slot_policy!(slot, value = release, allocation = release);

    let step = run_in!(strict, allocator = LayoutLimit(64), initial = u64::MAX, deltas = vec![1]).unwrap();
    let strict::Step::Stopped(rest) = step else { panic!("expected overflow"); };
    assert_eq!(slot_policy!(rest.recover(), value = keep, allocation = release), u64::MAX);
}
