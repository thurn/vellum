//! Whether a mana ability may be activated now: its "Activate only if" restrictions, and the
//! limit of a mana ability that can be activated only once, or only once each turn.
//!
//! Implements: none. Reads for the mana solver the limits the casting module implements.

use crate::card::{Ability, CostAction, Limit, ObjectAbility, Words};
use crate::continuous::rule_change;
use crate::filter::Evaluate as _;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;
use vellum_kernel::memos::AbilityKey;

/// Whether `player` may activate a mana ability of the permanent in `slot` now (see
/// [CR 602.5](https://yawgatog.com/resources/magic-rules/#R6025)): "A player can't begin to
/// activate an ability that's prohibited from being activated." Its "Activate only if you
/// control" and its "Activate only if [condition]" ([`Ability::condition`]) are read through
/// the words `words` returns, the second out of line, since only a game with such a card reads
/// one. The words are read only for an ability with one of the two, since most mana abilities
/// have neither. Whether a mana ability with an activation limit was activated is
/// [`used_up`]'s, asked only where such an ability can be activated: as a planned source and
/// as an option at priority.
#[inline]
pub(super) fn allowed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    a: &Ability,
    player: Seat,
    words: impl FnOnce() -> Words,
) -> bool {
    // A permanent that can't be sacrificed can't pay a cost that sacrifices it (see CR 118.3).
    if rule_change::cant_be_sacrificed(s, t, slot) && a.cost().does(CostAction::Sacrifice) {
        return false;
    }
    let (only_if_you_control, condition) = (a.only_if_you_control(), a.condition());
    if only_if_you_control.is_none() && condition.is_none() {
        return true;
    }
    let words = words();
    only_if_you_control.is_none_or(|f| {
        s.battlefield()
            .iter()
            .any(|&other| s.controller(other) == player && f.matches(s, t, other, player, &words))
    }) && condition
        .is_none_or(|condition| crate::interpret::holds_for_source(s, t, slot, condition, words))
}

/// Whether `a`, the ability `ability` of the permanent in `slot`, has an activation limit it has
/// reached: only once, and it was activated (see [CR 702.177a]): "'Exhaust — [Cost]: [Effect]'
/// means '[Cost]: [Effect]. Activate only once.'", or only once each turn, and it was activated
/// this turn (see [CR 602.5b]): "If an activated ability has a restriction on its use (for
/// example, 'Activate only once each turn'), the restriction continues to apply to that object
/// even if its controller changes." A mana ability with a limit is planned in sequence
/// (`crate::table::is_planned`), never a plain source. The use is kept under the
/// ability's [`AbilityKey`], so a limited ability the permanent was granted, has from a card
/// under it or was lent is limited as its own is, and apart from its own at the same index.
///
/// [CR 602.5b]: https://yawgatog.com/resources/magic-rules/#R6025b
/// [CR 702.177a]: https://yawgatog.com/resources/magic-rules/#R702177a
#[inline]
pub(super) fn used_up<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
) -> bool {
    let limit = a.limit();
    if limit == Limit::None {
        return false;
    }
    let key = AbilityKey::of(ability);
    if limit.is_once() {
        s.ability_used_once(slot, key)
    } else {
        s.ability_used_this_turn(slot, key)
    }
}

/// Records that `ability` of the permanent in `slot`, if it is a mana ability with an activation
/// limit, began to be activated, so it is not activated again (see [CR 702.177a]): "Activate only
/// once.", or not again this turn.
///
/// [CR 702.177a]: https://yawgatog.com/resources/magic-rules/#R702177a
#[inline]
pub(super) fn mark_used<L: Layout>(
    s: &mut State<L>,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
) -> Result<(), Full> {
    if a.limit() == Limit::None {
        return Ok(());
    }
    s.mark_limited_use(slot, a.limit(), AbilityKey::of(ability))
}
