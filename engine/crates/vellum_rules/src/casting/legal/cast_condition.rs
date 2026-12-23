//! Timing permissions and restrictions for the face a player proposes to cast.
//!
//! Implements: none. Checks permission under the casting rules (see CR 601.3).

use super::super::timing::{instant_speed, sorcery_timing};
use super::{
    Capability, Face, From, GameTable, Layout, Seat, Situation, State, Types, rule_change,
};

/// See CR 601.3: "A player can begin to cast a spell only if a rule or effect allows
/// that player to cast it and no rule or effect prohibits that player from casting it."
/// Even when a permission changes the cost or timing, the face's own restriction
/// still applies. "You" is the proposed caster.
#[inline]
pub(super) fn cast_condition_holds<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
) -> bool {
    !t.can(Capability::CastConditions)
        || face
            .cast_condition
            .is_none_or(|condition| crate::interpret::holds_for(s, t, slot, player, condition))
}

/// Whether the card in `slot` may be cast as `face` now, as far as its card types and the timing
/// rules say: what [`super::refused`] checks first, which depends only on the card and where it
/// is.
#[inline]
pub(super) fn in_time<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    face: &Face,
    from: From,
) -> bool {
    // CR 305.9: "If an object is both a land and another card type, it can be played only as
    // a land. It can't be cast as a spell." see CR 712.8c: "Only the face that will be face up
    // on the stack is evaluated to determine if it can be cast."
    if face.types.intersects(Types::LAND) {
        return false;
    }
    match from {
        // Sorcery timing first: it is three compares, lets any spell be cast, and is how
        // most spells are, so the rule changes are read only outside it.
        From::Priority | From::PriorityFree => {
            sorcery_timing(s, now.player)
                || (instant_speed(s, t, slot, face, now.player)
                    && !rule_change::cast_only_as_sorcery(s, t, now.player, face))
        }
        // During a resolution the stack is never empty, so a sorcery-speed limit forbids it.
        From::Resolution { .. } => !rule_change::cast_only_as_sorcery(s, t, now.player, face),
    }
}
