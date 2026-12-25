//! The costs of a modal spell's chosen modes, which add to its base or alternative cost.
//!
//! Implements: CR 702.120a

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
/// all, and escalate's cost once for each of them beyond the first ([CR 702.120a]): "For each
/// mode you choose beyond the first as you cast this spell, you pay an additional [cost]." A
/// copy of the spell isn't cast, so it pays neither.
///
/// [CR 702.120a]: https://yawgatog.com/resources/magic-rules/#R702120a
pub(in crate::casting) fn add_mode_costs(
    base: ManaCost<u64>,
    modal: &vellum_card::Modal,
    picks: vellum_card::ModePicks,
) -> ManaCost<u64> {
    let escalated = usize::from(picks.len().saturating_sub(1));
    let escalate = std::iter::repeat_n(modal.escalate, escalated);
    (modal.chosen(picks).map(|mode| mode.cost))
        .chain(escalate)
        .fold(base, |cost, added| {
            cost.map_generic(|_| 0u8)
                .plus(added)
                .map_generic(|generic| cost.generic.saturating_add(u64::from(generic)))
        })
}
