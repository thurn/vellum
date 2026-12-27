//! The rules changed about some permanents ([`PermanentRule`]) and about the counters a player gets:
//! abilities activated as though a creature had haste, a second loyalty ability or a second boast in
//! a turn, the creatures an Equipment can be attached to, and "you can't get additional poison
//! counters this turn".
//!
//! Implements: none. Reads rule changes after continuous effects have applied.

use vellum_card::{
    Ability, CostAction, CostPart, CounterKind, Governed, ObjectAbility, Objects, PermanentRule,
};

use super::makers::makers;
use crate::card::{Keywords, Types};
use crate::filter::Evaluate;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{Derived, ObjectMarks, RuleKind, State};
use crate::table::GameTable;

/// Whether summoning sickness keeps the permanent in `slot`, whose derived characteristics are `d`,
/// from paying {T} or {Q} (see CR 302.6): it is a creature that its controller hasn't controlled
/// since their turn began, has no haste (see CR 702.10c), and no rule lets them activate its
/// abilities as though it had ([`PermanentRule::ActivateAsThoughHasty`]). The last costs one test
/// of a creature that is new, in a game with no such card.
// Inline everywhere: every payability check asks it of each permanent its player controls.
#[allow(clippy::inline_always)]
#[inline(always)]
pub(crate) fn too_new_to_tap<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    d: &Derived<L>,
) -> bool {
    d.types.intersects(Types::CREATURE)
        && s.object(slot).is_summoning_sick()
        && !d.keywords.contains(Keywords::HASTE)
        && (t.rules_of(RuleKind::ActivatesAsThoughHasty).is_empty()
            || !said_to_be_hasty(s, t, slot))
}

/// Whether some permanent of the creature's controller says that they may activate its abilities
/// as though it had haste.
#[cold]
#[inline(never)]
fn said_to_be_hasty<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let controller = s.controller(slot);
    makers(s, t, RuleKind::ActivatesAsThoughHasty).any(|(maker, id, you)| {
        you == controller
            && matches!(t.rule(id).what, Governed::OfPermanents {
                permanents: Objects::All { filter, .. },
                rule: PermanentRule::ActivateAsThoughHasty,
            } if filter.matches(s, t, slot, you, &s.words_of(maker)))
    })
}

/// Whether `player` may activate one more loyalty ability of the permanent in `slot`, which had one
/// activated this turn: an effect allows that player two this turn, or a static ability the
/// permanent has says its controller, who alone activates it, may every turn
/// ([`PermanentRule::ActivateLoyaltyTwice`]), and the second is unused. An effect or an ability may
/// also say it of the planeswalkers its player controls ([`super::groups`]). Several of them still
/// allow two. It is an exception to see CR 606.3, which allows one only "if no player has previously
/// activated a loyalty ability of that permanent that turn." A player who gains control of the
/// permanent is not the one an effect allows, and a permanent that has lost the static ability says
/// nothing.
#[inline]
pub(crate) fn loyalty_again<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
) -> bool {
    let of_kind = t.rules_of(RuleKind::ActivatesLoyaltyTwice);
    !of_kind.is_empty()
        && !s.marks(slot).contains(ObjectMarks::LOYALTY_AGAIN)
        && ((super::restricted_by_an_effect(s, slot, of_kind)
            && (s.object_rule_numbers(s.object_ref(slot), of_kind))
                .any(|by| by as usize == player.index()))
            || super::says_of_itself(s, t, slot, of_kind)
            || super::groups::includes(s, t, slot, RuleKind::ActivatesLoyaltyTwice))
}

/// Whether the creature in `slot` may boast once more with `ability`, a boast ability of its that
/// was activated this turn: a permanent says that the creature can boast twice during each turn of
/// that permanent's controller ([`PermanentRule::BoastTwice`]), this is such a turn, and the second
/// activation is unused. It is an exception to the "only once each turn" of see CR 702.142a. One
/// test in a game with no such card.
#[inline]
pub(crate) fn boasts_again<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
) -> bool {
    !t.rules_of(RuleKind::BoastsTwice).is_empty()
        && s.uses_this_turn(t, slot, ability) < 2
        && said_to_boast_twice(s, t, slot)
}

/// Whether some permanent whose controller's turn it is says that the creature in `slot` can boast
/// twice.
#[cold]
#[inline(never)]
fn said_to_boast_twice<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let active = s.turn().active();
    makers(s, t, RuleKind::BoastsTwice).any(|(maker, id, you)| {
        you == active
            && matches!(t.rule(id).what, Governed::OfPermanents {
                permanents: Objects::All { filter, .. },
                rule: PermanentRule::BoastTwice,
            } if filter.matches(s, t, slot, you, &s.words_of(maker)))
    })
}

/// The most creatures that can attack the planeswalker in `slot` each combat, as its own abilities
/// say ([`PermanentRule::AttackedByAtMost`]), if they do. One that has lost the ability says none.
/// One test in a game with no such card.
#[inline]
pub(crate) fn attackers_allowed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Option<u8> {
    let of_kind = t.rules_of(RuleKind::AttackersLimited);
    if of_kind.is_empty() {
        return None;
    }
    least_allowed(s, t, slot)
}

#[cold]
#[inline(never)]
fn least_allowed<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Option<u8> {
    let own = super::object_rules(s, t, slot).common(t.rules_of(RuleKind::AttackersLimited));
    (own.iter())
        .filter(|&id| super::says_of_itself(s, t, slot, crate::state::Rules::NONE.with(id)))
        .filter_map(|id| {
            if let Governed::OfPermanents {
                rule: PermanentRule::AttackedByAtMost(limit),
                ..
            } = t.rule(id).what
            {
                Some(limit)
            } else {
                None
            }
        })
        .min()
}

/// Whether the abilities of the Equipment in `equipment` let it be attached to the permanent in
/// `host` ([`PermanentRule::AttachedOnlyTo`], see CR 701.3b): each that says what it can be attached
/// to accepts that permanent. An Equipment that has lost the ability may be attached to any
/// creature. One test in a game with no such card.
#[inline]
pub(crate) fn may_be_attached_to<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    equipment: L::Slot,
    host: L::Slot,
) -> bool {
    t.rules_of(RuleKind::AttachesOnlyTo).is_empty() || accepts_host(s, t, equipment, host)
}

#[cold]
#[inline(never)]
fn accepts_host<L: Layout>(s: &State<L>, t: &GameTable, equipment: L::Slot, host: L::Slot) -> bool {
    let own = super::object_rules(s, t, equipment).common(t.rules_of(RuleKind::AttachesOnlyTo));
    let you = s.controller(equipment);
    (own.iter())
        .filter(|&id| super::says_of_itself(s, t, equipment, crate::state::Rules::NONE.with(id)))
        .all(|id| {
            matches!(t.rule(id).what, Governed::OfPermanents {
                rule: PermanentRule::AttachedOnlyTo(hosts),
                ..
            } if hosts.matches(s, t, host, you, &s.words_of(equipment)))
        })
}

/// Whether a rule change in force keeps `player` from getting counters of `kind`
/// ([`Governed::GetCounters`], [`Governed::GetAnyCounters`]), so that they get none and no
/// replacement applies (see CR 614.17c). The layers must be up to date. One test in a game with no such card.
#[inline]
pub(crate) fn cant_get_counters<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    kind: CounterKind,
) -> bool {
    let of_kind = t.rules_of(RuleKind::CantGetCounters);
    !of_kind.is_empty()
        && s.rules_for(player).common(of_kind).iter().any(|id| {
            let what = t.rule(id).what;
            matches!(what, Governed::GetAnyCounters)
                || matches!(what, Governed::GetCounters(of) if of == kind)
        })
}

/// Whether a rule change in force keeps the permanent in `slot` from having counters of `kind`
/// put on it ([`PermanentRule::CantGetCounters`], see CR 122.1, see CR 122.6), or an effect on it
/// keeps it from having any ([`PermanentRule::CantGetAnyCounters`]), so that it gets none and no
/// replacement applies (see CR 614.17c). Two tests in a game with no such card.
#[inline]
pub(crate) fn permanent_cant_get_counters<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    kind: CounterKind,
) -> bool {
    (!t.rules_of(RuleKind::PermanentCantGetCounters).is_empty()
        && permanent_blocked_from_counters(s, t, slot, kind))
        || super::restricted_by_an_effect(
            s,
            slot,
            t.rules_of(RuleKind::PermanentCantGetAnyCounters),
        )
}

#[cold]
#[inline(never)]
fn permanent_blocked_from_counters<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    kind: CounterKind,
) -> bool {
    makers(s, t, RuleKind::PermanentCantGetCounters).any(|(maker, id, you)| {
        matches!(t.rule(id).what, Governed::OfPermanents {
            permanents: Objects::All { filter, .. },
            rule,
        } if rule.stops_counters(kind) && filter.matches(s, t, slot, you, &s.words_of(maker)))
    })
}

/// Whether the cost of `ability`, of the permanent in `slot`, puts on that permanent a counter that
/// it can't have, so that the cost can't be paid
/// (see CR 118.3). Two tests in a game with no such card.
#[inline]
pub(crate) fn costs_a_barred_counter<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: &Ability,
) -> bool {
    let rules = t
        .rules_of(RuleKind::PermanentCantGetCounters)
        .union(t.rules_of(RuleKind::PermanentCantGetAnyCounters));
    !rules.is_empty()
        && ability.cost().parts().iter().any(|part| {
            matches!(part, CostPart::This(CostAction::PutCounters(kind, _))
                if permanent_cant_get_counters(s, t, slot, *kind))
        })
}

/// [`permanent_cant_get_counters`] for an object entering the battlefield with counters
/// (see CR 122.6, see CR 614.12): checks the permanent as it would exist on the battlefield. No
/// effect that names a permanent is on one that is only entering (see CR 400.7).
/// One test in a game with no such card.
#[inline]
pub(crate) fn entering_cant_get_counters<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    kind: CounterKind,
    entering: crate::replacement::Entering<L>,
) -> Result<bool, crate::fixed::Full> {
    if t.rules_of(RuleKind::PermanentCantGetCounters).is_empty() {
        return Ok(false);
    }
    entering_blocked_from_counters(s, t, slot, kind, entering)
}

#[cold]
#[inline(never)]
fn entering_blocked_from_counters<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    kind: CounterKind,
    entering: crate::replacement::Entering<L>,
) -> Result<bool, crate::fixed::Full> {
    let entry = crate::replacement::event::Entry {
        controller: Some(entering.controller),
        ..entering.entry
    };
    crate::continuous::layers::entered(s, t, slot, entry, entering.copied, |as_it_would_exist| {
        makers(s, t, RuleKind::PermanentCantGetCounters).any(|(maker, id, you)| {
            matches!(t.rule(id).what, Governed::OfPermanents {
                permanents: Objects::All { filter, .. },
                rule,
            } if rule.stops_counters(kind) && filter.matches(as_it_would_exist, t, slot, you, &s.words_of(maker)))
        })
    })
}
