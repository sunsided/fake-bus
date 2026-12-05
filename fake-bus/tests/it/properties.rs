//! Property tests of the tick conversion.

use fake_bus::Micros;
use proptest::prelude::*;

proptest! {
    /// No nanosecond is lost: whole ticks plus the carried remainder add up to the input.
    #[test]
    fn ticks_conserve_time(steps in proptest::collection::vec(0_u64..10_000_000, 0..32)) {
        let mut ticks = Micros::new();
        let mut elapsed_ticks = 0_u64;
        for step in &steps {
            elapsed_ticks = elapsed_ticks.saturating_add(ticks.advance(*step));
        }
        let total: u64 = steps.iter().copied().sum();
        prop_assert_eq!(elapsed_ticks, total.checked_div(1_000).unwrap_or(0));
    }

    /// The chunks of `advance_u32` add up to the ticks of `advance`.
    #[test]
    fn u32_chunks_sum_to_ticks(ns in 0_u64..(1_u64 << 44_u32)) {
        let mut a = Micros::new();
        let mut b = Micros::new();
        let sum: u64 = a.advance_u32(ns).map(u64::from).sum();
        prop_assert_eq!(sum, b.advance(ns));
    }
}
