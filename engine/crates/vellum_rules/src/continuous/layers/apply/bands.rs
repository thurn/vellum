//! Taking every "bands with other" ability from a permanent in layer 6.
//!
//! Implements: none. Applies the change for the layer effects in the parent module.

use vellum_kernel::derive::Rederive;

use crate::card::AbilityIx;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::AbilityMask;
use crate::table::GameTable;

/// Removes every "bands with other" ability the permanent at `i` has now (see [CR 613.1f]):
/// those printed on its face, and each row of the table of grants that gives one. One granted
/// with a later timestamp stays (see [CR 613.7]). An effect that takes banding away does this too
/// (see [CR 702.22b]): "If an effect causes a permanent to lose banding, the permanent loses all
/// “bands with other” abilities as well."
///
/// [CR 613.1f]: https://yawgatog.com/resources/magic-rules/#R6131f
/// [CR 613.7]: https://yawgatog.com/resources/magic-rules/#R6137
/// [CR 702.22b]: https://yawgatog.com/resources/magic-rules/#R70222b
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "the layers read a permanent's printed face up, by each ability's place on it"
)]
pub(super) fn lose<L: Layout>(
    s: &mut Rederive<'_, L>,
    t: &GameTable,
    i: usize,
) -> Result<(), Full> {
    let slot = s.battlefield()[i];
    let mut granted = s.rows()[i].granted;
    let mut bits = granted;
    while !bits.is_empty() {
        let k = bits.lowest();
        bits = bits.without_lowest();
        if s.grant_rows()
            .get(k)
            .and_then(|row| row.ability(t))
            .is_some_and(|ability| ability.bands_with().is_some())
        {
            granted = granted.without_row(k);
        }
    }
    let mut lost = s.rows()[i].lost;
    let face = s.definition(slot).face(t);
    for (n, ability) in (0u8..).zip(face.abilities) {
        if ability.bands_with().is_some() {
            lost = lost.with(AbilityIx::new(n)).ok_or(Full::here())?;
        }
    }
    let d = &mut s.results()[i];
    d.granted = granted;
    d.lost = lost;
    Ok(())
}
