//! The permanents that can't be sacrificed, as "This token can't be sacrificed." and "You can't
//! sacrifice Treasure tokens." say, and those that can't be turned face up.
//!
//! Implements: none. The sacrifice module declares sacrifice (see CR 701.21).

use vellum_card::{Governed, Objects};

use super::{maker_of, makers, object_rules, own_condition_holds};
use crate::bitboard::Bitboard;
use crate::filter::Evaluate;
use crate::layout::Layout;
use crate::state::{RuleKind, Rules, State};
use crate::table::GameTable;

/// Whether an ability of the permanent in `slot`, of one attached to it or of one whose filter
/// accepts it, or an effect that has resolved, says that it can't be sacrificed (see
/// [CR 101.2]): "When a rule or effect allows or directs something to happen, and another effect
/// states that it can't happen, the "can't" effect takes precedence." So no effect sacrifices
/// it or offers it for a sacrifice, and a cost that sacrifices it can't be paid. One test while
/// no card of the game says it.
///
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
#[inline]
pub(crate) fn cant_be_sacrificed<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let of_kind = t.rules_of(RuleKind::CantBeSacrificed);
    !of_kind.is_empty() && kept(s, t, slot, of_kind)
}

/// [`cant_be_sacrificed`] in a game whose cards say it.
#[cold]
#[inline(never)]
fn kept<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot, of_kind: Rules) -> bool {
    // A permanent that says it of others may itself be sacrificed.
    let (mut of_itself, mut of_others) = (Rules::NONE, false);
    for id in of_kind.iter() {
        if t.rule(id).what.about() == Some(Objects::This) {
            of_itself = of_itself.with(id);
        } else {
            of_others = true;
        }
    }
    says_of_itself(s, t, slot, of_itself)
        || kept_by_an_effect(s, slot, of_itself)
        || kept_from_its_controller(s, slot, of_kind)
        || crate::continuous::combat_rules::attached_ban(s, t, slot, of_kind)
        || (of_others
            && s.object(slot).on_battlefield()
            && makers(s, t, RuleKind::CantBeSacrificed).any(|(maker, id, you)| {
                matches!(t.rule(id).what, Governed::BeSacrificed(Objects::All { filter, .. })
                    if filter.matches(s, t, slot, you, &s.words_of(maker)))
            }))
}

/// Whether a resolved effect says that the permanent in `slot` can't be sacrificed, whoever controls
/// it: "It can't be sacrificed this turn." The effect grants no ability, so it lasts through one
/// that takes all abilities from the permanent.
fn kept_by_an_effect<L: Layout>(s: &State<L>, slot: L::Slot, of_itself: Rules) -> bool {
    !of_itself.is_empty()
        && s.object(slot).on_battlefield()
        && !(s.effect_rules_on(s.object_ref(slot)))
            .common(of_itself)
            .is_empty()
}

/// Whether a resolved effect keeps the controller of the permanent in `slot` from sacrificing it:
/// "You can't sacrifice those creatures this turn." Its entry on the permanent has the seat of that
/// "you", and only a permanent's controller sacrifices it, so another player who gains control of it
/// may (see CR 701.21a).
fn kept_from_its_controller<L: Layout>(s: &State<L>, slot: L::Slot, of_kind: Rules) -> bool {
    s.object(slot).on_battlefield()
        && s.object_rule_numbers(s.object_ref(slot), of_kind)
            .any(|seat| usize::try_from(seat).is_ok_and(|seat| seat == s.controller(slot).index()))
}

/// The restriction on positive life payments, and on the sacrifices [`cant_sacrifice_to_pay`]
/// names, for casting and activation, including mana abilities. See CR 101.2: "the "can't" effect takes precedence."
/// See CR 602.2b: "The remainder of the process for activating an ability is identical to
/// the process for casting a spell listed in rules 601.2b-i." The rule applies to the total
/// cost (see CR 601.2f), not to a resolving effect.
#[inline]
pub(crate) fn payment_restricted<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: crate::ids::Seat,
) -> bool {
    let rules = t.rules_of(RuleKind::ForbidManaLifeAndNonlandSacrifice);
    !rules.is_empty() && !s.rules_for(player).common(rules).is_empty()
}

/// Whether the payer is barred from sacrificing this permanent as a cost (see CR 118.3:
/// "A player can't pay a cost without having the necessary resources to pay it fully.").
/// Read its current types: a land creature can still pay under the ban on nonland permanents,
/// and can't under the ban on creatures.
#[inline]
pub(crate) fn cant_sacrifice_to_pay<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: crate::ids::Seat,
    slot: L::Slot,
) -> bool {
    cant_be_sacrificed(s, t, slot)
        || (payment_restricted(s, t, player) && banned_from_paying(s, t, player, slot))
}

/// Whether one of the bans in force on `player` names a permanent of the types `slot` has now.
#[cold]
#[inline(never)]
fn banned_from_paying<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: crate::ids::Seat,
    slot: L::Slot,
) -> bool {
    let rules = t.rules_of(RuleKind::ForbidManaLifeAndNonlandSacrifice);
    let types = s.types(t, slot);
    s.rules_for(player).common(rules).iter().any(|id| {
        if matches!(t.rule(id).what, Governed::ForbidLifeAndCreatureSacrifice) {
            types.intersects(vellum_card::Types::CREATURE)
        } else {
            !types.intersects(vellum_card::Types::LAND)
        }
    })
}

/// Those of `objects` that no ability keeps from being sacrificed ([`cant_be_sacrificed`]).
#[inline]
pub(crate) fn sacrificable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    objects: Bitboard<L::Slot>,
) -> Bitboard<L::Slot> {
    let of_kind = t.rules_of(RuleKind::CantBeSacrificed);
    if of_kind.is_empty() {
        objects
    } else {
        objects.filter(|slot| !kept(s, t, slot, of_kind))
    }
}

/// Whether an ability the permanent in `slot` has now makes one of the rule changes `of_kind`
/// about itself, in a game whose cards can say one. A permanent that has lost the ability
/// may be sacrificed or attacked.
#[cold]
#[inline(never)]
pub(crate) fn says_of_itself<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    of_kind: Rules,
) -> bool {
    s.object(slot).on_battlefield()
        && object_rules(s, t, slot).common(of_kind).iter().any(|id| {
            (!s.any_abilities_lost() || maker_of(s, t, slot, id).is_some())
                && own_condition_holds(s, t, slot, id)
        })
}

/// Whether the face-down permanent in `slot` can't be turned face up, as an Aura on it or any
/// permanent's static ability says (see [CR 101.2]): "When a rule or effect allows or directs something to happen, and another effect
/// states that it can't happen, the "can't" effect takes precedence." One test while no card of
/// the game says it.
///
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
#[inline]
pub(crate) fn cant_turn_face_up<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let of_kind = t.rules_of(RuleKind::CantTurnFaceUp);
    !of_kind.is_empty()
        && (crate::continuous::combat_rules::attached_ban(s, t, slot, of_kind)
            || said_to_stay_down(s, t, slot))
}

/// Whether some permanent says that the permanents its filter accepts, `slot`'s among them, can't
/// be turned face up. The filter is read for that permanent's controller.
#[cold]
#[inline(never)]
fn said_to_stay_down<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    makers(s, t, RuleKind::CantTurnFaceUp).any(|(maker, id, you)| {
        matches!(t.rule(id).what, Governed::TurnFaceUp(Objects::All { filter, .. })
            if filter.matches(s, t, slot, you, &s.words_of(maker)))
    })
}
