//! Layer 7c's counters: +1/+1, -1/-1, other +X/+Y counters, and hone counters.
//!
//! Implements: none. Applies layer 7c's counters for its parent module.

use vellum_kernel::derive::Rederive;

use super::hone;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::table::{Capability, GameTable};

/// Layer 7c's counters (see [CR 613.4c]): "Effects and counters that modify power and/or
/// toughness (but don't set power and/or toughness to a specific number or value) are
/// applied." Additions commute, so they follow the layer's effects.
///
/// [CR 613.4c]: https://yawgatog.com/resources/magic-rules/#R6134c
#[inline]
pub(in super::super) fn counters<L: Layout>(
    s: &mut Rederive<'_, L>,
    t: &GameTable,
) -> Result<(), Full> {
    use vellum_kernel::Number as _;
    for i in 0..s.battlefield().len() {
        let c = s.object(s.battlefield()[i]).counters();
        if c.plus_one == c.minus_one {
            continue;
        }
        let d = &mut s.results()[i];
        let delta = c.plus_one.to_i64() - c.minus_one.to_i64();
        let adjust = |v: L::Pt| v.to_i64().checked_add(delta).and_then(L::Pt::try_from_i64);
        d.power = adjust(d.power).ok_or(Full::here())?;
        d.toughness = adjust(d.toughness).ok_or(Full::here())?;
    }
    other_counters(s)?;
    if t.can(Capability::HoneCounters) {
        hone::apply(s, t)?;
    }
    Ok(())
}

/// The same for the counters of other sizes, such as +1/+2 (see [CR 122.1a]): "A +X/+Y counter on
/// a creature ... adds X to that object's power and Y to that object's toughness."
///
/// [CR 122.1a]: https://yawgatog.com/resources/magic-rules/#R1221a
fn other_counters<L: Layout>(s: &mut Rederive<'_, L>) -> Result<(), Full> {
    use vellum_kernel::Number as _;
    let mut from = 0;
    loop {
        // The next row, so that nothing borrows the state while the results change.
        let next = s.other_pt_counters().nth(from);
        let Some((slot, (power, toughness), count)) = next else {
            return Ok(());
        };
        from += 1;
        let Some(position) = s.battlefield_position(slot) else {
            continue;
        };
        let d = &mut s.results()[position];
        let adjust = |v: L::Pt, each: i8| {
            count
                .to_i64()
                .checked_mul(each.into())
                .and_then(|change| v.to_i64().checked_add(change))
                .and_then(L::Pt::try_from_i64)
        };
        d.power = adjust(d.power, power).ok_or(Full::here())?;
        d.toughness = adjust(d.toughness, toughness).ok_or(Full::here())?;
    }
}
