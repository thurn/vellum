//! Taking every ability but its mana abilities from a permanent in layer 6: "All lands lose all
//! abilities except mana abilities."
//!
//! Implements: none. Applies the change for the layer effects in the parent module.

use vellum_kernel::derive::Rederive;
use vellum_kernel::filter::{is_mana_ability, prints_casting_ability};
use vellum_kernel::protection::Protections;

use crate::card::{AbilityIx, Keywords};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::{AbilityMask, Flag};
use crate::table::GameTable;

/// Removes every ability the permanent at `i` has now but its mana abilities, activated and
/// triggered (see [CR 605.1a], see [CR 605.1b]), and those of its basic land types among them
/// (see [CR 305.6]). So a land that enters under such an effect loses its "enters tapped" before
/// it applies (see [CR 614.12]). An ability granted with a later timestamp stays (see
/// [CR 613.7]). [`crate::state::LayerChange::LoseNonManaAbilities`].
///
/// [CR 305.6]: https://yawgatog.com/resources/magic-rules/#R3056
/// [CR 605.1a]: https://yawgatog.com/resources/magic-rules/#R6051a
/// [CR 605.1b]: https://yawgatog.com/resources/magic-rules/#R6051b
/// [CR 613.7]: https://yawgatog.com/resources/magic-rules/#R6137
/// [CR 614.12]: https://yawgatog.com/resources/magic-rules/#R61412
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
        let row = s.grant_rows()[k];
        if row.ability(t).is_some_and(is_mana_ability) {
            continue;
        }
        granted = granted.without_row(k);
        // A row that lends many abilities gives way to one that lends the mana abilities of them.
        if let Some(mana) = row.without_other_loans(t) {
            let place = s.grant_rows().iter().position(|had| *had == mana);
            let place = place.map_or_else(|| s.add_grant(mana), Ok)?;
            granted = granted.with_row(place).ok_or(Full::here())?;
        }
    }
    let mut lost = s.rows()[i].lost;
    if lost != L::AbilityMask::ALL {
        let face = s.definition(slot).face(t);
        // A copy may have abilities that its face does not print.
        let mut beyond = prints_casting_ability(face) || s.object(slot).flags().has(Flag::Copy);
        for (n, ability) in (0u8..).zip(face.abilities) {
            if !is_mana_ability(ability) {
                lost = lost.with(AbilityIx::new(n)).ok_or(Full::here())?;
                beyond = true;
            }
        }
        if beyond {
            lost = lost.with_beyond_mana();
        }
    }
    let d = &mut s.results()[i];
    d.granted = granted;
    d.lost = lost;
    d.keywords = d.keywords.intersection(Keywords::INTRINSIC_MANA);
    d.protection = Protections::NONE;
    Ok(())
}
