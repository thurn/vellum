//! Whether a tapped source may untap for mana with {Q}.
//!
//! Implements: none. Reads the untap symbol's restrictions (see CR 107.6) for the mana solver.

use crate::card::{Keywords, Types};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{Derived, State};
use crate::table::{Capability, GameTable, is_untap_with_mana_price};

/// Whether the permanent in `slot` may activate a mana ability with {Q} for `player` now
/// ([`crate::table::is_untap_with_mana_price`]): `player` controls it, it is tapped, it has such
/// an ability, and it is no creature with summoning
/// sickness (see [CR 107.6]): "A permanent that's already untapped can't be untapped again to
/// pay the cost. A creature's activated ability with the untap symbol in its activation cost
/// can't be activated unless the creature has been under its controller's control continuously
/// since their most recent turn began."
///
/// Settled limitation: the planner never taps a source for one of its abilities and then
/// untaps it with {Q} in the same payment. A source is read once, as it stands when the
/// payment begins, and no card needs both: Pili-Pala, whose ability this is, has no {T}
/// ability. Nor does it untap one with {Q} and then tap it as an outlet's cost, as Springleaf
/// Drum's "Tap an untapped creature you control" could tap Pili-Pala again. The other order,
/// the outlet tapping Pili-Pala and Pili-Pala then untapping, is counted by the search over
/// outlets (`mana::rich::outlets`), and a payment makes it with the outlet as one step and {Q}
/// in its plan. The brute-force reference (`reference::outlets`) does the same.
///
/// [CR 107.6]: https://yawgatog.com/resources/magic-rules/#R1076
#[cold]
#[inline(never)]
pub(in crate::mana) fn can_untap<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    d: &Derived<L>,
) -> bool {
    let o = s.object(slot);
    d.controller == player
        && o.is_tapped()
        && has_untap_ability(s, t, slot)
        && !(d.types.intersects(Types::CREATURE)
            && o.is_summoning_sick()
            && !d.keywords.contains(Keywords::HASTE))
}

/// Whether the permanent in `slot` may have a mana ability with {Q}: its face has one
/// ([`crate::table::FaceFacts::untaps_for_mana`]), its abilities may come from another face, or
/// one is granted to it, as Agatha's Soul Cauldron gives a creature the abilities of the
/// creature cards it has exiled (see [`super::abilities_if`]).
pub(in crate::mana) fn has_untap_ability<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> bool {
    s.definition(slot).facts(t).untaps_for_mana()
        || t.can(Capability::OtherFaceAbilities)
        || s.granted_abilities(t, slot)
            .any(|(_, a)| is_untap_with_mana_price(a))
}
