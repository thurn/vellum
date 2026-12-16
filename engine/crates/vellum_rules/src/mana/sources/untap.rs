//! Whether a tapped source may untap for mana with {Q}.
//!
//! Implements: none. Reads the untap symbol's restrictions (see CR 107.6) for the mana solver.

use crate::card::{Keywords, Types};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{Derived, State};
use crate::table::{Capability, GameTable, is_untap_with_mana_price};

/// Whether the permanent in `slot` may activate a mana ability with {Q} for `player` now
/// ([`crate::table::is_untap_with_mana_price`]): `player` controls it, it is tapped, its face
/// has such an ability ([`crate::table::FaceFacts::untaps_for_mana`]) or was granted one (as
/// Necrotic Ooze has the abilities of the creature cards in graveyards), and it is no creature with summoning
/// sickness (see [CR 107.6]): "A permanent that's already untapped can't be untapped again to
/// pay the cost. A creature's activated ability with the untap symbol in its activation cost
/// can't be activated unless the creature has been under its controller's control continuously
/// since their most recent turn began."
///
/// Settled limitation: the planner never taps a source for one of its abilities and then
/// untaps it with {Q} in the same payment. A source is read once, as it stands when the
/// payment begins, and no card needs both: Pili-Pala, whose ability this is, has no {T}
/// ability.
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
        && (s.definition(slot).facts(t).untaps_for_mana()
            || t.can(Capability::OtherFaceAbilities)
            || s.granted_abilities(t, slot)
                .any(|(_, a)| is_untap_with_mana_price(a)))
        && !(d.types.intersects(Types::CREATURE)
            && o.is_summoning_sick()
            && !d.keywords.contains(Keywords::HASTE))
}
