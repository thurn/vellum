//! Building the list of activated abilities a player can activate at priority (see CR 117.1b
//! and see CR 602.2).
//!
//! Implements: none. Calls the parent module's activation legality checks for priority decisions.

use crate::bitboard::Bitboard;
use crate::card::{AbilityKind, FaceAbility, ObjectAbility, Types};
use crate::continuous::rule_change;
use crate::decision::{Candidates, OPTIONS, Opt};
use crate::engine::collapse;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::state::{State, Zone, ZoneKey};
use crate::table::{Capabilities, Capability, GameTable};

use super::super::others::{
    ActivationRows, activation_rows, granted, has_others, has_others_derived,
};
use super::super::{Situation, card_grants, opponents, split_second};
use super::elsewhere::{self, seldom_used_zones};
use super::{activatable, activation_failure, has_no_effect, pointless};

/// Appends the abilities `player` can activate now. see CR 117.1b: "A player may activate an
/// activated ability any time they have priority."
#[expect(
    clippy::inline_always,
    reason = "keeps the common activation scan in the priority decision's hot path"
)]
#[inline(always)]
pub(in crate::casting::legal) fn activation_options<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    // Split second shares this test, which already reads the capabilities' second word, so
    // the common path costs no more for it.
    if t.can_any(
        const {
            Capabilities::any_of([
                Capability::Grants,
                Capability::Merges,
                Capability::AbilityUsedThisTurn,
                Capability::StackStatics,
                Capability::OpponentsActivate,
                Capability::ActivatesOnStack,
            ])
        },
    ) {
        return special_activation_options(s, t, now, out);
    }
    activation_options_for::<L, TARGETS, false>(s, t, now, out)
}

/// Only games with acquired abilities, per-ability limits, abilities that opponents activate or
/// split second need the extended scan. While a spell with split second is on the stack, it takes
/// back the casts the options hold and adds no activation but the special actions of cards in hand
/// ([`split_second`]); mana abilities and other special actions are added to the decision after
/// these.
#[cold]
#[inline(never)]
fn special_activation_options<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    if split_second::locks(s, t) {
        out.retain(|o| !matches!(o, Opt::Cast { .. }));
        if t.can(Capability::GivesCardAbilities) {
            card_grants::options(s, t, now, (false, true), out)?;
        }
        let hand = s.zone(ZoneKey::Of(now.player, Zone::Hand));
        let cards = hand.filter(|slot| t.activates_in(s.definition(slot).key(), Zone::Hand));
        return special_actions_from_hand(s, t, now, cards, out);
    }
    activation_options_for::<L, TARGETS, true>(s, t, now, out)?;
    if t.can(Capability::OpponentsActivate) {
        opponents::options(s, t, now, out)?;
    }
    if t.can(Capability::ActivatesOnStack) {
        elsewhere::on_the_stack(s, t, now, out)?;
    }
    Ok(())
}

#[allow(
    clippy::disallowed_methods,
    reason = "reads each own activated ability by its index from `FaceFacts::activated`"
)]
#[expect(
    clippy::inline_always,
    reason = "keeps the common activation scan in the priority decision's hot path"
)]
#[inline(always)]
fn activation_options_for<L: Layout, const TARGETS: bool, const CHECK_EXTRAS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let player = now.player;
    // Activations that would do nothing, left out for the player the profile hides them from,
    // where a card of the game has one.
    let prunes = TARGETS && s.profile().hides_pointless.contains(player) && t.needy();
    // Most objects have no activated ability; leaving them out before collapsing saves
    // comparing them. Whether one has is part of what collapsing compares (its card, face
    // and granted abilities), so the result is the same.
    let facts = |slot: L::Slot| s.definition(slot).facts(t);
    // Abilities that are not those of the face up: granted ones, and those of the cards under
    // a merged permanent, in a game with a card that grants one or merges.
    let others = CHECK_EXTRAS && t.can_either(Capability::Grants, Capability::Merges);
    let rows = if others {
        activation_rows(s, t)
    } else {
        ActivationRows::default()
    };
    let extra = |slot| others && has_others(s, t, slot, rows);
    // Only a permanent has abilities other objects granted it or cards under it, so the scan
    // of the battlefield reads them from the layer results it has in hand, and no object in
    // another zone has them.
    let activates = |slot, d: &crate::state::Derived<L>| {
        facts(slot).activates() || (others && has_others_derived(s, t, slot, d.granted, rows))
    };
    // CR 602.5: "A player can't begin to activate an ability that's prohibited from being
    // activated." Simple type locks use the same layer results as the controller check.
    let prohibited = rule_change::prohibitions(s, t, player);
    let types = if prohibited.is_empty() {
        Some(Types::NONE)
    } else if !CHECK_EXTRAS && rule_change::asks_each_ability(t, prohibited) {
        // Only the extended scan asks each ability about the ban ([`restricted`]).
        return special_activation_options(s, t, now, out);
    } else {
        rule_change::simple_lock_types(t, prohibited)
    };
    let permanents = match types {
        Some(Types::NONE) | None => activators_on_battlefield(s, player, activates),
        Some(types) => activators_on_battlefield(s, player, |slot, d| {
            !d.types.intersects(types) && activates(slot, d)
        }),
    };
    // See CR 113.6b: "An ability that states which zones it functions in functions only from
    // those zones." Leave out cards with only battlefield abilities before collapsing the hand.
    let hand = s.zone(ZoneKey::Of(player, Zone::Hand));
    let mut objects =
        permanents | hand.filter(|slot| t.activates_in(s.definition(slot).key(), Zone::Hand));
    if t.can_either(
        Capability::ActivatesFromGraveyardOrExile,
        Capability::LibraryTop,
    ) {
        objects |= seldom_used_zones(s, t, player);
        if t.can(Capability::GivesCardAbilities) {
            card_grants::options(s, t, now, (prunes, false), out)?;
        }
    }
    let objects = if types.is_none() {
        let allowed = rule_change::unprohibited(s, t, prohibited, player, objects);
        // A ban on a source's abilities, by its name say, stops none of its special actions.
        special_actions_from_hand(s, t, now, objects & hand & !allowed, out)?;
        allowed
    } else {
        objects
    };
    Candidates::<L>::extend_options(out, collapse(s, objects), |out, slot| {
        // Of its own abilities, only the activated ones can be activated (see CR 602.1), so the
        // rest are not checked; granted ones and those of the cards under a merged permanent
        // are checked out of line only when present. One it has lost
        // can't be activated (see CR 613.1f): asked once of a permanent that has them all, as
        // most have.
        let def = s.definition(slot);
        let face = def.face(t);
        let lost = !s.has_every_ability(slot);
        for i in def.facts(t).activated() {
            let ability = ObjectAbility::Own(i);
            let a = face.ability(FaceAbility::Own(i));
            debug_assert_eq!(a.kind(), AbilityKind::Activated);
            if (!lost || s.has(t, slot, ability))
                && activation_failure::<L, TARGETS, CHECK_EXTRAS>(s, t, now, slot, ability, a)
                    .is_none()
                && !(prunes && has_no_effect(s, t, slot, ability, a))
            {
                out.push(Opt::Activate { slot, ability })?;
            }
        }
        if extra(slot) {
            extra_activation_options(s, t, now, slot, rows, prunes, out)?;
        }
        Ok(())
    })
}

/// Appends the special actions that `now`'s player can take of `cards`, cards in their hand whose
/// activated abilities are not offered: a special action is no activated ability (see CR 116.2),
/// and split second allows it (see CR 702.61b).
#[allow(
    clippy::disallowed_methods,
    reason = "reads each own activated ability by its index from `FaceFacts::activated`"
)]
#[cold]
#[inline(never)]
fn special_actions_from_hand<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    cards: Bitboard<L::Slot>,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    if cards.is_empty() {
        return Ok(());
    }
    Candidates::<L>::extend_options(out, collapse(s, cards), |out, slot| {
        let def = s.definition(slot);
        let face = def.face(t);
        for i in def.facts(t).activated() {
            let ability = ObjectAbility::Own(i);
            let a = face.ability(FaceAbility::Own(i));
            if a.is_special_action()
                && activation_failure::<L, TARGETS, true>(s, t, now, slot, ability, a).is_none()
            {
                out.push(Opt::Activate { slot, ability })?;
            }
        }
        Ok(())
    })
}

/// CR 602.2: "Only an object's controller (or its owner, if it doesn't have a controller)
/// can activate its activated ability unless the object specifically says otherwise."
/// Read each permanent's controller alongside its derived characteristics.
#[inline]
fn activators_on_battlefield<L: Layout>(
    s: &State<L>,
    player: Seat,
    activates: impl Fn(L::Slot, &crate::state::Derived<L>) -> bool,
) -> Bitboard<L::Slot> {
    s.permanents_with_derived()
        .filter(|&(slot, d)| d.controller == player && activates(slot, d))
        .map(|(slot, _)| slot)
        .collect()
}

/// Out of line: appends granted and merged activated abilities of `slot`, only in games with
/// `Capability::Grants` or `Capability::Merges`.
#[allow(
    clippy::disallowed_methods,
    reason = "reads an activated ability by its place on the face `activated` names"
)]
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn extra_activation_options<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    rows: ActivationRows,
    prunes: bool,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let lost = !s.has_every_ability(slot);
    let def = s.definition(slot);
    let face = def.face(t);
    for (ability, printed) in granted(s, t, slot, true, rows) {
        // A copy of a Thespian's Stage that is given "this ability" has two instances of it
        // (see [CR 113.2c]): "If an object has multiple instances of the same ability, each
        // instance functions independently." Activating one is activating the same ability
        // as the other, so a grant of what the face already says is not offered again.
        //
        // [CR 113.2c]: https://yawgatog.com/resources/magic-rules/#R1132c
        if printed.is_some_and(|granted| {
            def.facts(t)
                .activated()
                .any(|i| face.ability(FaceAbility::Own(i)).repeats(granted))
        }) {
            continue;
        }
        let legal = if let Some(a) = printed {
            activation_failure::<L, TARGETS, true>(s, t, now, slot, ability, a).is_none()
        } else {
            (!lost || s.has(t, slot, ability)) && activatable(s, t, now, slot, ability)
        };
        if legal
            && !(prunes
                && printed.map_or_else(
                    || pointless(s, t, slot, ability),
                    |a| has_no_effect(s, t, slot, ability, a),
                ))
        {
            out.push(Opt::Activate { slot, ability })?;
        }
    }
    Ok(())
}
