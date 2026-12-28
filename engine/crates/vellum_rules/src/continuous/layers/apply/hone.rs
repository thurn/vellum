//! Hone counters: the power that the ones on an Equipment give the creature it is attached to
//! ([CR 122.1j]).
//!
//! Implements: CR 122.1j
//!
//! [CR 122.1j]: https://yawgatog.com/resources/magic-rules/#R1221j

use vellum_card::Subtype;
use vellum_kernel::Number as _;
use vellum_kernel::derive::Rederive;

use crate::card::Types;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::table::GameTable;

/// Adds the power that hone counters give (see [CR 122.1j]): "A hone
/// counter on an Equipment gives +1/+0 to any creature that Equipment is attached to."
///
/// The counters give it and no ability does, so an Equipment that has lost its abilities still
/// gives it. The types that make one permanent an Equipment and the other a creature are read as the
/// layers before this one left them. In layer 7c with the other counters
/// ([CR 613.4c]): "Effects and counters that modify power and/or toughness (but don't set power
/// and/or toughness to a specific number or value) are applied."
///
/// [CR 122.1j]: https://yawgatog.com/resources/magic-rules/#R1221j
/// [CR 613.4c]: https://yawgatog.com/resources/magic-rules/#R6134c
#[cold]
#[inline(never)]
pub(super) fn apply<L: Layout>(s: &mut Rederive<'_, L>, t: &GameTable) -> Result<(), Full> {
    let mut from = 0;
    loop {
        // The next one, so that nothing borrows the state while the results change.
        let next = s.hone_counters().nth(from);
        let Some((slot, count)) = next else {
            return Ok(());
        };
        from += 1;
        let Some(at) = s.battlefield_position(slot) else {
            continue;
        };
        let host = s.object(slot).attached_to();
        let Some(host) = host.and_then(|host| s.battlefield_position(host)) else {
            continue;
        };
        if !s.rows()[at]
            .subtypes
            .contains(t.subtypes(), Subtype::Equipment)
            || !s.rows()[host].types.intersects(Types::CREATURE)
        {
            continue;
        }
        let d = &mut s.results()[host];
        let power = d.power.to_i64().checked_add(count.to_i64());
        d.power = power.and_then(L::Pt::try_from_i64).ok_or(Full::here())?;
    }
}
