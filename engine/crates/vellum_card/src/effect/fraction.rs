//! The arithmetic of [`Amount::Fraction`](crate::Amount::Fraction).

/// [`Amount::Fraction`] of `whole`.
pub const fn fraction(whole: u64, divisor: u8, round_up: bool) -> u64 {
    let divisor = divisor as u64;
    if divisor == 0 {
        0
    } else if round_up {
        whole.div_ceil(divisor)
    } else {
        whole / divisor
    }
}
