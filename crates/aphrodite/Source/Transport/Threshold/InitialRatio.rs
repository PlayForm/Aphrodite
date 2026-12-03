//! Initial compression-ratio EMA (×100: 2.0×) - conservative startup value that avoids a startup scale-up in the threshold auto-tune.

/// Initial compression-ratio EMA (×100: 2.0×) - conservative startup value that
/// avoids a startup scale-up in the threshold auto-tune. Single source of truth
/// for the `RatioEma` initializers in `build_state` and the test fixtures
/// (W2-8) so the two can never diverge again.
pub(crate) const Const:u64 = 200;
