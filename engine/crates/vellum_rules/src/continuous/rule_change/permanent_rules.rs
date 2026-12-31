//! The rules changed about some permanents ([`PermanentRule`]) and about the counters a player gets:
//! abilities activated as though a creature had haste, more loyalty abilities or a second boast in
//! a turn, the creatures an Equipment can be attached to, and "you can't get additional poison
//! counters this turn".
//!
//! Implements: none. Reads rule changes after continuous effects have applied.

use vellum_card::{
    Ability, AbilitySources, CostAction, CostPart, CounterKind, Governed, ObjectAbility, Objects,
    PermanentRule,
};

use super::super::land_plays;
use super::makers::makers;
use crate::card::{Keywords, Types};
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _};
use crate::state::{Count, Derived, ObjectMarks, RuleKind, Rules, State};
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
                permanents: permanents @ (Objects::All { filter, .. }
                    | Objects::Other(&Objects::All { filter, .. })),
                rule: PermanentRule::ActivateAsThoughHasty,
            } if (maker != slot || !matches!(permanents, Objects::Other(_)))
                && filter.matches(s, t, slot, you, &s.words_of(maker)))
    })
}

/// Whether a rule keeps every player from activating the abilities with {T} in their costs of the
/// permanent in `slot` ([`Governed::ActivateTapAbilities`], see [CR 602.5]): "A player can't begin
/// to activate an ability that's prohibited from being activated." Every check that its {T} can be
/// paid asks this, for mana abilities too, so its other abilities, {Q} among them, are left alone,
/// and so is tapping it for another object's cost. One test in a game with no such card.
///
/// [CR 602.5]: https://yawgatog.com/resources/magic-rules/#R6025
// Inline everywhere: every payability check asks it of each permanent its player controls.
#[allow(clippy::inline_always)]
#[inline(always)]
pub(crate) fn tap_abilities_banned<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    !t.rules_of(RuleKind::CantActivateWithTap).is_empty() && said_to_ban_tap(s, t, slot)
}

/// Whether some permanent says so of the one in `slot`: of what it is attached to, or of the
/// permanents a filter accepts, read for its controller.
#[cold]
#[inline(never)]
fn said_to_ban_tap<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    makers(s, t, RuleKind::CantActivateWithTap).any(|(maker, id, you)| {
        let Governed::ActivateTapAbilities(sources) = t.rule(id).what else {
            unreachable!("a ban on abilities with {{T}} in their costs");
        };
        if let AbilitySources::Matching(filter) = sources {
            s.object(slot).on_battlefield() && filter.matches(s, t, slot, you, &s.words_of(maker))
        } else {
            s.object(maker).attached_to() == Some(slot)
        }
    })
}

/// Whether the loyalty abilities of the permanent in `slot` may be activated any time its
/// controller could cast an instant: a static ability of its own says so and its condition holds
/// ([`super::says_of_itself`]), or a static ability or a resolved effect says it of the
/// planeswalkers its player controls ([`super::groups`]), one that entered since among them. Usually
/// it is "during a main phase of their turn" (see [CR 606.3]). One test in a game with no such card.
///
/// [CR 606.3]: https://yawgatog.com/resources/magic-rules/#R6063
#[inline]
pub fn loyalty_as_instant<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let of_kind = t.rules_of(RuleKind::LoyaltyAsInstant);
    !of_kind.is_empty() && said_to_be_instant(s, t, slot, of_kind)
}

#[cold]
#[inline(never)]
fn said_to_be_instant<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    of_kind: Rules,
) -> bool {
    // A permanent that says it of a group need not be one of that group.
    let of_itself = of_kind.without(t.group_rules_of(RuleKind::LoyaltyAsInstant));
    super::says_of_itself(s, t, slot, of_itself)
        || super::groups::includes(s, t, slot, RuleKind::LoyaltyAsInstant)
        || an_emblem_says_it_is_instant(s, t, slot, of_kind)
}

/// Whether an emblem of the controller of the permanent in `slot` says its loyalty abilities may
/// be activated as instants, among the rule changes `of_kind` (see [CR 114.4]): "Abilities of
/// emblems function in the command zone."
///
/// [CR 114.4]: https://yawgatog.com/resources/magic-rules/#R1144
#[allow(clippy::disallowed_methods, reason = "an emblem's one face")]
fn an_emblem_says_it_is_instant<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    of_kind: Rules,
) -> bool {
    let holder = s.controller(slot);
    let emblems = s.player(holder).emblems().iter();
    let mut abilities = emblems
        .flat_map(|&card| t.def(card).faces.iter())
        .flat_map(|face| face.abilities);
    abilities.any(|ability| {
        let Some(rule) = ability.rule() else {
            return false;
        };
        let vellum_card::Governed::ActivateLoyaltyAbilities(vellum_card::Objects::All {
            filter,
            ..
        }) = rule.what
        else {
            return false;
        };
        t.rule_id(rule).is_some_and(|id| of_kind.contains(id))
            && filter.matches_x(s, t, slot, holder, &vellum_card::Words::NONE, 0)
    })
}

/// Whether `player` may activate one more loyalty ability of the permanent in `slot`, which had one
/// activated this turn: it may be activated twice ([`loyalty_twice`]), or an effect lets them
/// activate each planeswalker they control again ([`Governed::ExtraLoyaltyActivations`]) more often
/// than they have so far ([`State::extra_loyalty_used`]).
#[inline]
pub(crate) fn loyalty_again<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
) -> bool {
    loyalty_twice(s, t, slot, player)
        || (!t.rules_of(RuleKind::ExtraLoyaltyActivations).is_empty()
            && loyalty_extra(s, t, slot, player))
}

/// Whether the permanent in `slot` is a planeswalker `player` controls of which they have an extra
/// loyalty activation left ([`loyalty_again`]).
#[cold]
#[inline(never)]
fn loyalty_extra<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot, player: Seat) -> bool {
    let d = s.derived(slot);
    d.types.intersects(Types::PLANESWALKER)
        && d.controller == player
        && (s.extra_loyalty_used(slot, player) as u64)
            < u64::from(land_plays::extra_loyalty_activations(s, t, player))
}

/// Records that `player` begins to activate one more loyalty ability of the permanent in `slot`,
/// which had one activated this turn ([`loyalty_again`]). It uses the second activation of a
/// permanent that may be activated twice first, since any other effect's is kept by its player.
#[cold]
#[inline(never)]
pub(crate) fn loyalty_begun_again<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
) -> Result<(), Full> {
    if loyalty_twice(s, t, slot, player) {
        s.mark(slot, ObjectMarks::LOYALTY_AGAIN)
    } else {
        s.note_extra_loyalty(slot, player)
    }
}

/// Counts a loyalty ability of the permanent in `slot` that `player` activates, if the permanent is
/// a planeswalker, in a game a card of which asks ([`Count::PlaneswalkerLoyaltyActivations`]).
#[inline]
pub(crate) fn count_loyalty<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
) -> Result<(), Full> {
    let count = Count::PlaneswalkerLoyaltyActivations;
    if t.tally_place(count, vellum_card::Span::ThisTurn).is_some()
        && s.derived(slot).types.intersects(Types::PLANESWALKER)
    {
        s.count_by(t, count, player, L::Count::ONE)?;
    }
    Ok(())
}

/// Whether `player` may activate a second loyalty ability of the permanent in `slot`, which had one
/// activated this turn: an effect allows that player two this turn, or a static ability the
/// permanent has says its controller, who alone activates it, may every turn
/// ([`PermanentRule::ActivateLoyaltyTwice`]), and the second is unused. An effect or an ability may
/// also say it of the planeswalkers its player controls ([`super::groups`]). Several of them still
/// allow two. It is an exception to see CR 606.3, which allows one only "if no player has previously
/// activated a loyalty ability of that permanent that turn." A player who gains control of the
/// permanent is not the one an effect allows, and a permanent that has lost the static ability says
/// nothing.
#[inline]
fn loyalty_twice<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot, player: Seat) -> bool {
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
/// creature. Nor may one be attached to a creature that "can't be equipped"
/// ([`PermanentRule::CantBeEquipped`]) while it has that ability. Two tests in a game with no such
/// card.
#[inline]
pub(crate) fn may_be_attached_to<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    equipment: L::Slot,
    host: L::Slot,
) -> bool {
    (t.rules_of(RuleKind::AttachesOnlyTo).is_empty() || accepts_host(s, t, equipment, host))
        && (t.rules_of(RuleKind::CantBeEquipped).is_empty()
            || !super::says_of_itself(s, t, host, t.rules_of(RuleKind::CantBeEquipped)))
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

/// Whether the permanent in `host` doesn't say that it "can't be enchanted"
/// ([`PermanentRule::CantBeEnchanted`]) and no other Aura on it says that it "can't be enchanted by
/// other Auras" ([`PermanentRule::CantBeEnchantedByOthers`]), so that the Aura in `aura` may enchant
/// it as far as that goes (see [CR 303.4]): "Other effects can limit what a permanent can be
/// enchanted by." Two tests in a game with no such card.
///
/// [CR 303.4]: https://yawgatog.com/resources/magic-rules/#R3034
#[inline]
pub(crate) fn may_join_auras<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    aura: L::Slot,
    host: L::Slot,
) -> bool {
    (t.rules_of(RuleKind::TakesNoAura).is_empty()
        || !super::says_of_itself(s, t, host, t.rules_of(RuleKind::TakesNoAura)))
        && (t.rules_of(RuleKind::CantBeEnchantedByOthers).is_empty()
            || !said_to_be_alone(s, t, aura, host))
}

#[cold]
#[inline(never)]
fn said_to_be_alone<L: Layout>(s: &State<L>, t: &GameTable, aura: L::Slot, host: L::Slot) -> bool {
    makers(s, t, RuleKind::CantBeEnchantedByOthers)
        .any(|(maker, ..)| maker != aura && s.object(maker).attached_to() == Some(host))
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
/// put on it ([`PermanentRule::CantGetCounters`], see CR 122.1, see CR 122.6), or a static ability
/// (its own or another permanent's) or an effect on it keeps it from having any
/// ([`PermanentRule::CantGetAnyCounters`]), so that it gets none and no replacement applies (see
/// CR 614.17c). Two tests in a game with no such card.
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
        let Governed::OfPermanents { permanents, rule } = t.rule(id).what else {
            return false;
        };
        let about_it = if let Objects::All { filter, .. } = permanents {
            filter.matches(s, t, slot, you, &s.words_of(maker))
        } else if permanents == Objects::AttachedTo {
            s.object(maker).attached_to() == Some(slot)
        } else {
            permanents == Objects::This && maker == slot
        };
        about_it && rule.stops_counters(kind)
    })
}

/// The most counters of `kind` that the permanent in `slot` can have, if a static ability of its own
/// says so ([`PermanentRule::CountersAtMost`], see CR 704.5r). One test in a game with no such card.
#[inline]
pub(crate) fn counter_limit<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    kind: CounterKind,
) -> Option<u8> {
    if t.rules_of(RuleKind::CountersAtMost).is_empty() {
        None
    } else {
        (counter_limits(s, t).into_iter())
            .filter(|&(maker, of, _)| maker == slot && of == kind)
            .map(|(_, _, limit)| limit)
            .min()
    }
}

/// Each permanent that can't have more than some number of counters of a kind, with both
/// ([`PermanentRule::CountersAtMost`]).
#[cold]
#[inline(never)]
pub(crate) fn counter_limits<L: Layout>(
    s: &State<L>,
    t: &GameTable,
) -> Vec<(L::Slot, CounterKind, u8)> {
    makers(s, t, RuleKind::CountersAtMost)
        .filter_map(|(maker, id, _)| {
            if let Governed::OfPermanents {
                rule: PermanentRule::CountersAtMost(kind, limit),
                ..
            } = t.rule(id).what
            {
                Some((maker, kind, limit))
            } else {
                None
            }
        })
        .collect()
}

/// Whether a rule change in force keeps counters of `kind` from being removed from the permanent
/// in `slot` ([`Governed::RemoveCounters`], see CR 122.1). The layers must be up to date. One
/// test in a game with no such card.
#[inline]
pub(crate) fn permanent_cant_remove_counters<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    kind: CounterKind,
) -> bool {
    !t.rules_of(RuleKind::CantRemoveCounters).is_empty()
        && permanent_blocked_from_removing(s, t, slot, kind)
}

#[cold]
#[inline(never)]
fn permanent_blocked_from_removing<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    kind: CounterKind,
) -> bool {
    makers(s, t, RuleKind::CantRemoveCounters).any(|(maker, id, you)| {
        let Governed::RemoveCounters { on, kind: barred } = t.rule(id).what else {
            return false;
        };
        if barred != kind {
            return false;
        }
        if let Objects::All { filter, .. } = on {
            filter.matches(s, t, slot, you, &s.words_of(maker))
        } else if on == Objects::AttachedTo {
            s.object(maker).attached_to() == Some(slot)
        } else {
            on == Objects::This && maker == slot
        }
    })
}

/// Whether the cost of `ability`, of the permanent in `slot`, puts on or removes from that
/// permanent a counter that it can't have or lose, so that the cost can't be paid
/// (see CR 118.3). One test of a cost that moves no counter of its own permanent, compiled into the
/// check of every activation.
#[expect(clippy::inline_always, reason = "a call costs more than its one test")]
#[inline(always)]
pub(crate) fn costs_a_barred_counter<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: &Ability,
) -> bool {
    let cost = ability.cost();
    (cost.acts_on_itself_otherwise() || cost.is_loyalty())
        && moves_a_barred_counter(s, t, slot, ability)
}

/// [`costs_a_barred_counter`] of a cost that may move a counter of its own permanent.
#[cold]
#[inline(never)]
fn moves_a_barred_counter<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: &Ability,
) -> bool {
    let rules = t
        .rules_of(RuleKind::PermanentCantGetCounters)
        .union(t.rules_of(RuleKind::PermanentCantGetAnyCounters))
        .union(t.rules_of(RuleKind::CantRemoveCounters));
    !rules.is_empty()
        && ability.cost().parts().iter().any(|part| {
            if let CostPart::This(CostAction::PutCounters(kind, _)) = part {
                permanent_cant_get_counters(s, t, slot, *kind)
            } else if let CostPart::This(
                CostAction::RemoveCounter(Some(kind)) | CostAction::RemoveCounters(Some(kind), _),
            ) = part
            {
                permanent_cant_remove_counters(s, t, slot, *kind)
            } else if let CostPart::Loyalty(change) = part
                && *change < 0
            {
                permanent_cant_remove_counters(s, t, slot, CounterKind::Loyalty)
            } else {
                false
            }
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
        }) || makers(as_it_would_exist, t, RuleKind::PermanentCantGetCounters).any(|(maker, id, _)| {
            // "This creature can't have counters put on it." is an ability the object has only
            // once it has entered.
            maker == slot
                && matches!(t.rule(id).what, Governed::OfPermanents {
                    permanents: Objects::This,
                    rule,
                } if rule.stops_counters(kind))
        })
    })
}
