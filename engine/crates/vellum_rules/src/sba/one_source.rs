//! The creatures that the damage marked on them destroys only once a single source dealt enough of it, as
//! "This creature can't be destroyed by lethal damage unless lethal damage dealt by a single source is
//! marked on it." says ([`PermanentRule::LethalDamageFromOneSource`]).
//!
//! Implements: none. Changes what CR 704.5g, which the parent module declares, applies to.

use vellum_card::{Governed, PermanentRule, Subtype, Types};
use vellum_kernel::Number as _;

use crate::bitboard::Bitboard;
use crate::continuous::rule_change;
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::{Capability, GameTable};

/// Takes out of `graveyard`, the permanents that state-based actions put into graveyards, each creature
/// that is there only for the damage of several sources. The deathtouch of a source is read after this
/// (see CR 704.5h). Nothing but one test while no permanent is there.
#[inline]
pub(super) fn spare<L: Layout>(s: &State<L>, t: &GameTable, graveyard: &mut Bitboard<L::Slot>) {
    if !graveyard.is_empty() && t.can(Capability::MarksDamageBySource) {
        *graveyard = graveyard.filter(|slot| !holds_out(s, t, slot) || goes_anyway(s, t, slot));
    }
}

/// Whether the ability of the creature in `slot` keeps the damage marked on it from destroying it now.
#[inline]
pub(super) fn protects<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    t.can(Capability::MarksDamageBySource) && holds_out(s, t, slot)
}

#[cold]
#[inline(never)]
fn holds_out<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let d = s.derived(slot);
    d.types.contains(Types::CREATURE)
        && s.most_marked_by_one(slot).to_i64() < rule_change::lethal_total(s, t, slot, d.toughness)
        && rule_change::makers(s, t, RuleKind::LethalDamage).any(|(maker, id, _)| {
            maker == slot
                && matches!(
                    t.rule(id).what,
                    Governed::OfPermanents {
                        rule: PermanentRule::LethalDamageFromOneSource,
                        ..
                    }
                )
        })
}

/// Whether the creature in `slot` is put into the graveyard whatever damage is marked on it: with
/// toughness 0 (see CR 704.5f), as a planeswalker with no loyalty (see CR 704.5i), or as an Aura
/// attached to nothing it can enchant (see CR 704.5m).
#[cold]
#[inline(never)]
fn goes_anyway<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let d = s.derived(slot);
    let aura = t.subtypes().has(Subtype::Aura);
    let toughness = d.toughness;
    toughness <= L::Pt::ZERO
        || (d.types.contains(Types::PLANESWALKER) && s.object(slot).counters().loyalty.is_zero())
        || (aura.possible() && aura.of(d.subtypes) && super::aura_to_graveyard(s, t, slot))
}
