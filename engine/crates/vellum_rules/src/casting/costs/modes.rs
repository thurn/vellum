//! The costs of a modal spell's chosen modes, which add to its base or alternative cost.
//!
//! Implements: none. The modes' costs are part of the total cost the parent module adds up.

use crate::layout::Layout;
use crate::state::State;
use vellum_card::{Castings, Face, ManaCost};

/// Mode payments add to the base or alternative cost before taxes, discounts and minimums.
#[cold]
#[inline(never)]
pub(super) fn chosen_mode_cost<L: Layout>(
    s: &State<L>,
    spell: L::Slot,
    face: &Face,
    castings: Castings,
    base: ManaCost<u64>,
) -> ManaCost<u64> {
    let picks = s.spell_modes(spell);
    if picks.is_empty() {
        return base;
    }
    face.spell_ability_with(castings)
        .and_then(vellum_card::Ability::modes)
        .map_or(base, |modal| add_mode_costs(base, modal, picks))
}

/// `base` with the costs of the modes `picks` chooses of `modal` added, colored symbols and
/// all.
pub(in crate::casting) fn add_mode_costs(
    base: ManaCost<u64>,
    modal: &vellum_card::Modal,
    picks: vellum_card::ModePicks,
) -> ManaCost<u64> {
    modal.chosen(picks).fold(base, |cost, mode| {
        cost.map_generic(|_| 0u8)
            .plus(mode.cost)
            .map_generic(|generic| cost.generic.saturating_add(u64::from(generic)))
    })
}
