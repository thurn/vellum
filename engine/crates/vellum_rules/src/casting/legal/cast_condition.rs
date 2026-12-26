//! Timing permissions and restrictions for the face a player proposes to cast.
//!
//! Implements: CR 205.4e

use vellum_card::Supertypes;

use super::super::timing::{flash_cost_fits, instant_speed, sorcery_timing};
use super::granted::cost_as_instant;
use super::ways::free_as_instant;
use crate::table::Capabilities;

use super::{
    Capability, Castings, Face, From, GameTable, Layout, Seat, Situation, State, Types, rule_change,
};

/// What a face may say of when and how it is cast, beside its costs and its card types.
pub(super) const CAST_LIMITS: Capabilities = Capabilities::any_of([
    Capability::CastConditions,
    Capability::CantSpendMana,
    Capability::FlashConditions,
]);

/// See CR 601.3: "A player can begin to cast a spell only if a rule or effect allows
/// that player to cast it and no rule or effect prohibits that player from casting it."
/// Even when a permission changes the cost or timing, the face's own restriction
/// still applies. "You" is the proposed caster. A legendary instant or sorcery has the
/// restriction of its supertype too ([`may_cast_legendary`]).
#[inline]
pub(super) fn cast_condition_holds<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
) -> bool {
    !t.can(Capability::CastConditions)
        || (face
            .cast_condition
            .filter(|_| !face.cast_condition_of_flashback)
            .is_none_or(|condition| crate::interpret::holds_for(s, t, slot, player, condition))
            && (!face.is_legendary_spell() || may_cast_legendary(s, player)))
}

/// Whether casting `face` of the card in `slot` with the options `costs` is within the limit a
/// card puts on its flashback alone ([`Face::flashback_only_if`], see
/// [CR 601.3](https://yawgatog.com/resources/magic-rules/#R6013)): "A player can begin to cast a
/// spell only if a rule or effect allows that player to cast it".
fn flashback_condition_holds<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
) -> bool {
    face.cast_condition
        .filter(|_| face.cast_condition_of_flashback && costs.pays_printed_flashback(face))
        .is_none_or(|condition| crate::interpret::holds_for(s, t, slot, player, condition))
}

/// Whether `player` may cast a legendary instant or sorcery ([CR 205.4e]): "A player can’t cast a
/// legendary instant or sorcery spell unless that player controls a legendary creature or a
/// legendary planeswalker." Only a legal cast is begun, so losing the permanent afterwards
/// changes nothing.
///
/// [CR 205.4e]: https://yawgatog.com/resources/magic-rules/#R2054e
#[cold]
#[inline(never)]
fn may_cast_legendary<L: Layout>(s: &State<L>, player: Seat) -> bool {
    s.battlefield().iter().any(|&slot| {
        let d = s.derived(slot);
        d.controller == player
            && d.supertypes.contains(Supertypes::LEGENDARY)
            && d.types
                .intersects(Types::CREATURE.union(Types::PLANESWALKER))
    })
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

/// Whether the face's limits on the way of casting it that `costs` pay allow it: a limit on its
/// flashback alone, and the cost it asks for flash.
#[inline]
pub(super) fn way_allowed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
    from: From,
) -> bool {
    flashback_condition_holds(s, t, player, slot, face, costs)
        && pays_for_flash_if_needed(s, t, player, slot, face, costs, from)
}

/// Whether a cast of `face` with `costs` pays the cost the face asks for flash
/// ([`crate::card::CastingOption::AdditionalForFlash`]) if it needs it now, and only then.
#[inline]
fn pays_for_flash_if_needed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
    from: From,
) -> bool {
    // A spell cast as another spell or ability resolves needs no flash (see CR 608.2g). A free cost
    // and the flash it gives come from the same rule (see CR 118.9a).
    let otherwise = || {
        matches!(from, From::Resolution { .. })
            || costs.is_free() && free_as_instant(s, t, player, slot, face)
            || t.can(Capability::KeyedCostRule) && cost_as_instant(s, t, player, slot, face, costs)
    };
    !t.can(Capability::FlashConditions)
        || flash_cost_fits(s, t, player, slot, face, costs, otherwise)
}
