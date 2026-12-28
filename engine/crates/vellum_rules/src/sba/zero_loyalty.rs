//! The planeswalkers that stay on the battlefield with no loyalty, as "Planeswalkers you control
//! aren't put into their owners' graveyards for having 0 loyalty." says
//! ([`PermanentRule::SurvivesZeroLoyalty`]).
//!
//! Implements: none. Changes what CR 704.5i, which the parent module declares, applies to.

use vellum_card::{Governed, Keywords, Objects, PermanentRule, Subtype, Types};
use vellum_kernel::Number as _;

use crate::bitboard::Bitboard;
use crate::continuous::rule_change;
use crate::filter::Evaluate as _;
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::GameTable;

/// Takes out of `graveyard`, the permanents that state-based actions put into graveyards, each
/// planeswalker that is there only for having loyalty 0 and that a rule change lets stay. Nothing
/// but one test while no permanent is there.
#[inline]
pub(super) fn spare<L: Layout>(s: &State<L>, t: &GameTable, graveyard: &mut Bitboard<L::Slot>) {
    if !graveyard.is_empty() && !t.rules_of(RuleKind::SurvivesZeroLoyalty).is_empty() {
        *graveyard = graveyard.filter(|slot| !stays(s, t, slot) || goes_anyway(s, t, slot));
    }
}

/// Whether the permanent in `slot` is a planeswalker with loyalty 0 that some permanent keeps from
/// the graveyard. The filter is read for the permanent that says it.
#[inline]
pub(super) fn stays<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    !t.rules_of(RuleKind::SurvivesZeroLoyalty).is_empty() && kept(s, t, slot)
}

#[cold]
#[inline(never)]
fn kept<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    s.derived(slot).types.contains(Types::PLANESWALKER)
        && s.object(slot).counters().loyalty.is_zero()
        && rule_change::makers(s, t, RuleKind::SurvivesZeroLoyalty).any(|(maker, id, you)| {
            matches!(t.rule(id).what, Governed::OfPermanents {
                permanents: Objects::All { filter, .. },
                rule: PermanentRule::SurvivesZeroLoyalty,
            } if filter.matches(s, t, slot, you, &s.words_of(maker)))
        })
}

/// Whether the planeswalker in `slot` is put into the graveyard whatever its loyalty is: as a
/// creature with toughness 0 or lethal damage (see CR 704.5f and see CR 704.5g), or as an Aura
/// attached to nothing it can enchant (see CR 704.5m).
#[cold]
#[inline(never)]
fn goes_anyway<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let d = s.derived(slot);
    let aura = t.subtypes().has(Subtype::Aura);
    (d.types.contains(Types::CREATURE)
        && ({ d.toughness } <= L::Pt::ZERO
            || (super::by_power::lethal(s, t, slot)
                && !d.keywords.contains(Keywords::INDESTRUCTIBLE))))
        || (aura.possible() && aura.of(d.subtypes) && super::aura_to_graveyard(s, t, slot))
}
