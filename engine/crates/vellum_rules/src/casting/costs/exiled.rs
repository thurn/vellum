//! What casting an exiled card would cost, which the interface shows on the card.
//!
//! Implements: none. Adds up the cost that an effect lets a player cast the card for.

use vellum_card::{CastingOption, PermitStatus};

use crate::card::{Castings, FaceIx, ManaCost, Types};
use crate::continuous::rule_change;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{State, Zone};
use crate::table::GameTable;

/// What casting the exiled card in `slot` would cost `player` now under the effect that lets
/// them, when that differs from its mana cost. Plotted and foretold cards show what they
/// will cost from the turn they enter exile, before their owners may cast them.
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
    // Only the owner sees the face and cost. Read the permission even before it allows
    // casting (see CR 702.143a, "after the current turn has ended").
    let foretold = if s.object(slot).face().is_face_down() {
        let permission = s
            .cast_permissions()
            .find(|p| p.card == s.object_ref(slot) && p.terms.status.is_foretold());
        if let Some(p) = permission {
            if p.terms.player != player {
                return None;
            }
            card = card.turned(t, FaceIx::FRONT);
        }
        permission
    } else {
        None
    };
    let face = card.face(t);
    if !face.playable() || face.types.intersects(Types::LAND) {
        return None;
    }
    let printed = face.cost.map_generic(u64::from);
    let base = if let Some(permit) =
        foretold.or_else(|| super::super::start::permission(s, t, player, slot, FaceIx::FRONT))
    {
        let terms = permit.terms;
        let base = if terms.status == PermitStatus::Foretold {
            face.casting
                .iter()
                .find(|option| matches!(option, CastingOption::Foretell(_)))?
                .cost()
                .map_generic(u64::from)
        } else if terms.status == PermitStatus::ForetoldForLess {
            // A missing mana cost cannot be reduced to {0} (see CR 118.6).
            if !face.has_mana_cost {
                return None;
            }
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
