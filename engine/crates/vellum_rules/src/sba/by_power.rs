//! The creatures whose power says what damage is lethal to them, as "Lethal damage dealt to creatures
//! you control is determined by their power rather than their toughness." says
//! ([`vellum_card::PermanentRule::LethalDamageByPower`]).
//!
//! Implements: none. Changes what CR 704.5g compares the damage with.

use vellum_card::{Keywords, Subtype, Types};
use vellum_kernel::Number as _;

use crate::bitboard::Bitboard;
use crate::continuous::rule_change;
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::GameTable;

/// Settles again, in `graveyard`, which of those creatures state-based actions put into graveyards:
/// [`super::doomed`] compared the damage with their toughness. One test in a game with no such
/// card.
#[inline]
pub(super) fn judge<L: Layout>(s: &State<L>, t: &GameTable, graveyard: &mut Bitboard<L::Slot>) {
    if !t.rules_of(RuleKind::LethalDamage).is_empty() {
        judge_again(s, t, graveyard);
    }
}

/// A creature with toughness 0 or less is put into the graveyard whatever its power is (see
/// CR 704.5f), as is a planeswalker with no loyalty and an Aura attached to nothing it can enchant.
#[cold]
#[inline(never)]
fn judge_again<L: Layout>(s: &State<L>, t: &GameTable, graveyard: &mut Bitboard<L::Slot>) {
    let aura = t.subtypes().has(Subtype::Aura);
    for (slot, d) in s.permanents_with_derived() {
        if !d.types.contains(Types::CREATURE)
            || { d.toughness } <= L::Pt::ZERO
            || !rule_change::judged_by_power(s, t, slot)
        {
            continue;
        }
        let dies = (lethal(s, t, slot) && !d.keywords.contains(Keywords::INDESTRUCTIBLE))
            || (d.types.contains(Types::PLANESWALKER)
                && s.object(slot).counters().loyalty.is_zero())
            || (aura.possible() && aura.of(d.subtypes) && super::aura_to_graveyard(s, t, slot));
        if dies {
            graveyard.insert(slot);
        } else {
            graveyard.remove(slot);
        }
    }
}

/// [`super::lethal_damage`] of the creature in `slot`, by its power where a rule change says so, and of
/// one source where its own ability asks for that ([`super::one_source`]).
pub(super) fn lethal<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    if super::one_source::protects(s, t, slot) {
        return false;
    }
    let (d, o) = (s.derived(slot), s.object(slot));
    if t.rules_of(RuleKind::LethalDamage).is_empty() {
        return super::lethal_damage(d, o);
    }
    d.types.contains(Types::CREATURE)
        && { d.toughness } > L::Pt::ZERO
        && o.damage().to_i64() >= rule_change::lethal_total(s, t, slot, d.toughness)
}
