//! What casting an exiled card would cost, which the interface shows on the card.
//!
//! Implements: none. Adds up the cost that an effect lets a player cast the card for.

use vellum_card::PermitStatus;

use crate::card::{Castings, FaceIx, ManaCost, Types};
use crate::continuous::rule_change;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{State, Zone};
use crate::table::GameTable;

/// What casting the exiled card in `slot` would cost `player` now under the effect that lets
/// them, when that differs from its mana cost: none when no effect lets them cast it now, and
/// none for a card foretold for its own foretell cost, which its label describes instead. A plotted card shows what it
/// will cost from the turn in which it was plotted, before its owner may cast it.
/// [CR 601.2f](https://yawgatog.com/resources/magic-rules/#R6012f): "The total cost is the
/// mana cost or alternative cost (as determined in rule 601.2b), plus all additional costs and
/// cost increases, and minus all cost reductions." An airbent card's alternative cost is {2}
/// (see CR 701.65a).
#[allow(
    clippy::disallowed_methods,
    reason = "the card in exile shows the cost of its face up, the one the client draws"
)]
pub fn cost_from_exile<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> Option<ManaCost<u64>> {
    if s.object(slot).zone() != Zone::Exile {
        return None;
    }
    let mut card = s.copiable(slot);
    // Its owner sees the face of a foretold card, which lies face down.
    if s.object(slot).face().is_face_down() && s.is_foretold(slot) {
        card = card.turned(t, FaceIx::FRONT);
    }
    let face = card.face(t);
    if !face.playable() || face.types.intersects(Types::LAND) {
        return None;
    }
    let printed = face.cost.map_generic(u64::from);
    let base =
        if let Some(permit) = super::super::start::permission(s, t, player, slot, FaceIx::FRONT) {
            let terms = permit.terms;
            if terms.status == PermitStatus::Foretold {
                return None;
            }
            let base = if terms.status == PermitStatus::ForetoldForLess {
                vellum_card::foretell_cost_for_less(face.cost).map_generic(u64::from)
            } else if terms.waives_mana_cost() {
                ManaCost::NONE.map_generic(u64::from)
            } else {
                printed
            };
            base.map_generic(|n| n.saturating_add(u64::from(terms.generic())))
        } else if s.cast_permissions().any(|p| {
            p.card.slot == slot
                && p.terms.player == player
                && p.terms.status == PermitStatus::Plotted
                && p.terms.waives_mana_cost()
        }) {
            // Its owner can't cast it yet, or not at this moment (see CR 702.170d).
            ManaCost::NONE.map_generic(u64::from)
        } else {
            // The permanent that exiled the card lets it be cast for its mana cost, or only for
            // nothing.
            if super::super::exiled::permission(s, t, player, slot)?.free {
                ManaCost::NONE.map_generic(u64::from)
            } else {
                printed
            }
        };
    let cost = rule_change::spell_cost(s, t, player, slot, face, Castings::NONE, 0, base).ok()?;
    (cost != printed).then_some(cost)
}
