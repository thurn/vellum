//! How half of an amount is rounded, and two raised to a power.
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

/// Two raised to the power `x` ([`TwoToTheX`](vellum_card::Amount::TwoToTheX)), or the largest number an amount can be
/// where that is smaller. The largest number is still more than any library has cards, so a
/// player told to draw that many draws from an empty library (see CR 121.4). A result that the
/// `Small` layout has no room for becomes [`Full`](crate::fixed::Full) where the amount is used, as any other does.
pub(super) fn two_to_the(x: u64) -> i64 {
    (u32::try_from(x).ok())
        .and_then(|x| 2i64.checked_pow(x))
        .unwrap_or(i64::MAX)
}

#[cfg(test)]
mod tests {
    use super::two_to_the;

    #[test]
    fn a_power_of_two_never_wraps() {
        assert_eq!([0, 1, 3, 8, 62].map(two_to_the), [1, 2, 8, 256, 1 << 62]);
        assert_eq!([63, 64, 1 << 32, u64::MAX].map(two_to_the), [i64::MAX; 4]);
    }
}
