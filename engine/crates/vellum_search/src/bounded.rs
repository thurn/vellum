//! The bounds on the numbers the AI's heuristic scores are built from.
//!
//! In [`Large`](vellum_engine::Large) a power, a count of counters or an amount of mana can be
//! any 64-bit number, and the scores add constants to them, multiply them by weights and sum
//! them over objects in plain `i32` arithmetic, which panics on overflow in a debug build.
//! Saturating at `i32::MAX` does not help: `1 + i32::MAX` overflows as well. So every game
//! quantity a score reads goes through [`quantity`], and every object's worth is kept within
//! [`WORTH`], each far enough below `i32::MAX` that the arithmetic built on them cannot
//! overflow. No game is decided by telling apart two quantities above the bound.
//!
//! A layout's number (a [`Number`]: power, toughness, life, damage, a count of counters or
//! mana) is read through [`Quantity`], never through `Number::to_i64` or
//! `to_i32_saturating`, which keep the full 64-bit value. The `bounded-quantity` source check
//! refuses those calls everywhere else in this crate's code outside its tests. A product or
//! difference of two unbounded `i64` reads overflows as surely as the `i32` sums did.
//!
//! The `huge_numbers` tests in `tests/all` play games whose creatures and planeswalkers start
//! with more counters than an `i32` holds, so a score that reads a quantity without the bound
//! panics there.

use vellum_engine::Number;

/// The largest magnitude [`quantity`] returns. A thousand times it still fits in an `i32`.
pub(crate) const QUANTITY: i32 = 1 << 20;

/// The largest magnitude of what one object is worth (`Policy::value`). A hundred objects'
/// worth, plus a bonus of a thousand times a quantity, still fits in an `i32`.
pub(crate) const WORTH: i32 = 1 << 23;

const _: () = assert!(
    (QUANTITY as i64) * 1000 + (WORTH as i64) * 100 <= i32::MAX as i64,
    "the bounds leave no room for the arithmetic built on them"
);

/// A game quantity (power, life, a count of counters, mana or objects) as a score reads it:
/// clamped to `-QUANTITY..=QUANTITY`.
#[inline]
pub(crate) fn quantity(n: impl TryInto<i64>) -> i32 {
    match n.try_into() {
        // The clamp puts it in range, so the cast keeps its value.
        #[allow(clippy::cast_possible_truncation)]
        Ok(n) => n.clamp(-i64::from(QUANTITY), i64::from(QUANTITY)) as i32,
        // Only an unsigned number above `i64::MAX` fails to convert.
        Err(_) => QUANTITY,
    }
}

/// A layout's number as a score reads it, clamped as [`quantity`] clamps.
pub(crate) trait Quantity {
    /// The number clamped to `-QUANTITY..=QUANTITY`.
    fn quantity(self) -> i32;

    /// [`Quantity::quantity`] widened, for arithmetic that is done in `i64`.
    #[inline]
    fn quantity_i64(self) -> i64
    where
        Self: Sized,
    {
        i64::from(self.quantity())
    }
}

impl<N: Number> Quantity for N {
    #[inline]
    fn quantity(self) -> i32 {
        quantity(self.to_i64())
    }
}

/// A score of what one object is worth, clamped to `-WORTH..=WORTH`.
#[inline]
pub(crate) fn worth(v: i32) -> i32 {
    v.clamp(-WORTH, WORTH)
}
