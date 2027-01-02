//! Whether a chosen target is still legal as its spell or ability resolves.
//!
//! Implements: none. Applies the parent module's rules on checking targets.

use super::{
    Ability, AbilityTarget, GameTable, Itself, Layout, StackEntry, State, Target, TargetSpec,
    different, entry_candidates, player_targetable, restricted, target_spec, together,
};
use crate::layout::Queue as _;

/// Whether a chosen target is still legal as its spell or ability resolves
/// (see [CR 608.2b](https://yawgatog.com/resources/magic-rules/#R6082b)): "A target that's no
/// longer in the zone it was in when it was targeted is illegal. Other changes to the game
/// state may cause a target to no longer be legal". A zone change gives the object a new
/// incarnation, so a stale reference is illegal, and an ability that has left the stack is
/// gone ([`AbilityTarget::Gone`]). A player who gains protection from everything "can't be
/// targeted by spells or abilities" (see [CR 702.16j]).
///
/// [CR 702.16j]: https://yawgatog.com/resources/magic-rules/#R70216j
pub(crate) fn still_legal<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    ability: &Ability,
    target: Target<L>,
) -> bool {
    match ability.targets().get(target.spec().index()) {
        Some(spec) => still_legal_for_spec(s, t, entry, spec, target),
        // A target of a card spliced onto the spell (see CR 702.47d).
        None => crate::casting::splice::still_legal(s, t, entry, target),
    }
}

pub(crate) fn still_legal_for_spec<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    spec: &TargetSpec,
    target: Target<L>,
) -> bool {
    let you = entry.controller();
    let itself = Itself::resolving(entry);
    let Some(r) = target.as_object() else {
        if let Some(player) = target.as_player() {
            return player_targetable(s, t, spec, player, you, itself, entry.source());
        }
        return ability_still_legal(s, t, entry, spec, target);
    };
    if !s.is_current(r) {
        return false;
    }
    let among_all;
    let spec = if restricted::restricts(spec) {
        among_all = restricted::among_all(s, t, entry, spec, target.spec());
        &among_all
    } else {
        spec
    };
    entry_candidates(s, t, entry, spec, itself)
        .objects
        .contains(r.slot)
        // "That opponent controls" / "that player's graveyard" (see CR 608.2b): the one it was chosen for.
        && target
            .chosen_for()
            .is_none_or(|of| s.controller_or_owner(r.slot) == Some(of))
        // "From their graveyard": the target player's card (see CR 608.2b).
        && spec
            .owned_by_target
            .or(spec.owned_by_controller_of_target)
            .is_none_or(|owner| restricted::owned_by_chosen(s, entry, owner, r.slot))
        // "Attached to that creature" (see CR 608.2b).
        && spec.attached_to_target.is_none_or(|of| {
            restricted::attached_to_chosen(s, entry, of, r.slot) && host_legal(s, t, entry, of)
        })
        // "That player controls" (see CR 608.2b).
        && spec
            .controlled_by_target
            .is_none_or(|of| restricted::controlled_as_chosen(s, entry, of, r.slot))
        // "Their opponents control" (see CR 608.2b).
        && spec
            .controlled_by_opponent_of_target
            .is_none_or(|of| restricted::opposing_chosen(s, entry, of, r.slot))
        // "That shares a card type with it" (see CR 608.2b).
        && spec
            .shares_card_type_with
            .is_none_or(|of| {
                restricted::shares_type_with_chosen(s, t, entry, (of, spec.shares_among), r.slot)
            })
        // "With equal or lesser mana value" or power (see CR 608.2b).
        && spec
            .at_most_target
            .is_none_or(|of| restricted::at_most_chosen(s, t, entry, of, r.slot))
        && spec
            .blocked_this_turn_by_target
            .is_none_or(|of| restricted::blocked_by_chosen(s, entry, of, r.slot, true))
        && (!together::compared(spec) || together::still_legal(s, t, entry, spec, target))
        && spec
            .different
            .is_none_or(|quality| different::still_differs(s, t, entry, target, quality))
}

/// Whether the target of the spec `of`, which another spec's permanent is attached to, is
/// still legal: of an illegal one, nothing is "that creature", as Fiery Annihilation's ruling
/// says of its Equipment.
#[cold]
#[inline(never)]
fn host_legal<L: Layout>(s: &State<L>, t: &GameTable, entry: &StackEntry<L>, of: u8) -> bool {
    crate::state::placed(entry.targets.as_slice())
        .filter(|(_, host)| host.spec().index() == usize::from(of))
        .any(|(_, host)| {
            target_spec(s, t, entry, host.spec())
                .is_some_and(|spec| still_legal_for_spec(s, t, entry, spec, host))
        })
}

/// [`still_legal`] for an ability target: out of line, as [`ability_domain`] is.
#[cold]
#[inline(never)]
fn ability_still_legal<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    spec: &TargetSpec,
    target: Target<L>,
) -> bool {
    let Some(AbilityTarget::At(place)) = target.as_ability() else {
        return false;
    };
    let itself = Itself::resolving(entry);
    let set = entry_candidates(s, t, entry, spec, itself);
    place < 64 && set.abilities & (1 << place) != 0
}
