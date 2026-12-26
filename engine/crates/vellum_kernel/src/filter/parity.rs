//! Whether a number is odd or even, as "with an odd mana value" asks.
//!
//! Implements: none. Reads the numbers that other modules find.

use vellum_card::{Comparison, StatValue};

/// Whether `have` is odd or even as `value` asks, or is not where the comparison is no "equal to".
/// 0 is even.
#[cold]
pub(super) fn parity_holds(have: i64, cmp: Comparison, value: StatValue) -> bool {
    let odd = have.rem_euclid(2) == 1;
    (odd == (value == StatValue::Odd)) == (cmp == Comparison::Equal)
}
