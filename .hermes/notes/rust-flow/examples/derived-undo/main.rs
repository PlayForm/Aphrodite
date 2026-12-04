mod algebra;
mod batch;
#[macro_use]
mod macros;
#[path = "../allocator-flow/storage.rs"]
mod storage;

use algebra::Map;
use batch::Refusal;
use storage::LayoutLimit;

// The declared expression supplies only forward behavior.
behavior!(ROTATE, domain = 256, |x| x.rotate_left(1));
behavior!(SAT3, domain = 256, |x| x.saturating_add(3));
const TWICE: Map = SAT3.then(SAT3);

reversible!(rotate, map = crate::ROTATE, budget_bits = 0);
reversible!(saturate, map = crate::SAT3, budget_bits = 2);
reversible!(twice, map = crate::TWICE, budget_bits = 3);

// Four cache *classes*: bypass, looked up/absent, looked up/expired, fresh.
// These maps model verdicts. They do not execute or undo a cache mutation.
behavior!(HAS_PAYLOAD, domain = 4, |class| if class == 3 { 1 } else { 0 });
behavior!(REQUEST_EXIT, domain = 4, |class| match class {
    0 => 0,       // bypass
    1 | 2 => 1,   // miss
    _ => 2,       // hit
});
behavior!(EXIT_WITH_EVICTION, domain = 4, |class| match class {
    0 => 0,       // bypass
    1 => 1,       // miss without eviction
    2 => 3,       // miss with eviction
    _ => 2,       // hit
});
reversible!(payload, map = crate::HAS_PAYLOAD, budget_bits = 2);
reversible!(request, map = crate::REQUEST_EXIT, budget_bits = 1);
reversible!(observed, map = crate::EXIT_WITH_EVICTION, budget_bits = 0);

fn data(bytes: &[u8]) -> Vec<u8, LayoutLimit> {
    let mut values = Vec::new_in(LayoutLimit(64));
    values.try_reserve_exact(bytes.len()).expect("demo buffer fits");
    values.extend_from_slice(bytes);
    values
}

fn main() {
    assert_eq!((rotate::MAX_BITS, saturate::MAX_BITS, twice::MAX_BITS), (0, 2, 3));
    assert_eq!((payload::MAX_BITS, request::MAX_BITS, observed::MAX_BITS), (2, 1, 0));

    let inputs = [7, 249, 250, 255];
    let values = data(&inputs);
    let allocation = values.as_ptr();
    // Exactly 0 + 3 + 3 + 3 = 9 bits. A one-byte journal allocator refuses.
    let refusal = twice::apply(values, LayoutLimit(1)).err().expect("expected reserve failure");
    assert!(matches!(refusal.reason, Refusal::Reserve(_)));
    assert_eq!(refusal.values.as_slice(), &inputs[..]);
    assert_eq!(refusal.values.as_ptr(), allocation);

    let ticket = twice::apply(refusal.values, LayoutLimit(2))
        .unwrap_or_else(|_| panic!("two journal bytes suffice"));
    assert_eq!(ticket.view(), &[13, 255, 255, 255]);
    assert_eq!((ticket.journal_bits(), ticket.journal_bytes()), (9, 2));
    let original = ticket.undo();
    assert_eq!(original.as_slice(), &inputs[..]);
    assert_eq!(original.as_ptr(), allocation);

    // Reversible permutation: a zero-byte journal limit succeeds.
    let rotation = rotate::apply(original, LayoutLimit(0))
        .unwrap_or_else(|_| panic!("permutation needs no journal storage"));
    assert_eq!(rotation.journal_bytes(), 0);
    let rotated = rotation.commit();
    assert_eq!(rotated.as_slice(), &[14, 243, 245, 255]);
    assert_eq!(rotated.as_ptr(), allocation);

    let classes = data(&[0, 1, 2, 3]);
    let ticket = request::apply(classes, LayoutLimit(1))
        .unwrap_or_else(|_| panic!("two one-bit miss receipts fit"));
    assert_eq!(ticket.view(), &[0, 1, 1, 2]);
    assert_eq!(ticket.journal_bits(), 2);
    assert_eq!(ticket.undo().as_slice(), &[0, 1, 2, 3]);

    let invalid = data(&[0, 4]);
    let rejected = request::apply(invalid, LayoutLimit(0)).err().expect("outside finite domain");
    assert!(matches!(rejected.reason, Refusal::OutsideDomain { index: 1, input: 4 }));
    assert_eq!(rejected.values.as_slice(), &[0, 4]);
}
