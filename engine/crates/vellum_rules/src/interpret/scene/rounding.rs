//! How half of an amount is rounded.
//!
//! Implements: none. The rule is CR 107.1a, see `scene`.

/// Under (see [CR 107.1a]), "If a spell or ability could generate a fractional number, the spell
/// or ability will tell you whether to round up or down."
///
/// [CR 107.1a]: https://yawgatog.com/resources/magic-rules/#R1071a
pub(super) fn round_half(value: i64, round_up: bool) -> i64 {
    let half = value.div_euclid(2);
    half + i64::from(round_up && value.rem_euclid(2) != 0)
}
