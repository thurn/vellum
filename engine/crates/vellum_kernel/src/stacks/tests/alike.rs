//! A token taken off a stack is alike with the tokens that stay, in all that the state says of it
//! or names it in, and two tokens join in one stack only when they are alike in the same things.

use super::*;
use crate::effects::damage_sources::TurnFact;
use crate::effects::{Affects, MoveReplacement, OneTime, Subject};
use crate::layout::Queue as _;
use crate::PlayerSet;
use crate::memos::{LinkKind, PackedLife};
use crate::stacks::TokenMerge;
use crate::state::ObjectRef;

/// A game with a stack of three 2/2 tokens.
fn three() -> (GameTable, State<Large>, LargeSlot) {
    let (t, mut s) = dealt_large();
    let what = Copiable::of_card(LargeCardIx::FIRST);
    let stack = make_battlefield_stack(&t, &mut s, Seat::P0, 3, what);
    (t, s, stack)
}

/// The stack and the token taken off it.
fn split(s: &mut State<Large>, stack: LargeSlot) -> [ObjectRef<Large>; 2] {
    s.flags.derived_dirty = false;
    let one = s.split_token_stack(&mut Sink::off(), stack, 1).unwrap();
    [stack, one].map(|slot| s.object_ref(slot))
}

fn merge(s: &mut State<Large>) {
    s.flags.derived_dirty = false;
    s.coalesce_tokens(|_, _| TokenMerge::AnyTimestamp);
}

#[test]
fn a_split_token_has_each_kind_of_memo_counter_effect_and_tracker() {
    let (t, mut s, stack) = three();
    let card = LargeCardIx::FIRST;
    let this = s.object_ref(stack);
    let on = Affects::object(this);
    let permanent = s.permanent(this).unwrap();
    let rule = t.rule_id(&LOYALTY).unwrap();
    let two = 2;
    for memo in [
        Memo::X(two),
        Memo::Cast,
        Memo::Damaged,
        Memo::DamageTaken(two),
        Memo::Monstrous,
        Memo::DealtCombatDamage,
        Memo::Solved,
        Memo::NotedLife(PackedLife(3)),
        Memo::Devoured(two),
        Memo::TurnedFaceDown,
        Memo::CombatDamaged(PlayerSet::only(Seat::P1)),
        Memo::Holds([1, 2]),
        Memo::DeclaredThisCombat,
        Memo::BlockedThisTurn,
    ] {
        s.remember(stack, memo).unwrap();
    }
    for tracker in Tracker::ALL {
        s.trackers.set(tracker, stack, true);
    }
    for &kind in CounterKind::ALL {
        let object = s.current(this).unwrap();
        let _ = s.add_counters(object, kind, 2, false).unwrap();
    }
    // An effect on a set of permanents stands between effects on the stack alone, so the order
    // they began in shows whether the split kept it.
    let flying = LayerChange::AddKeywords(Keywords::FLYING);
    let haste = LayerChange::AddKeywords(Keywords::HASTE);
    let start = |s: &mut State<Large>, effect| {
        s.start_effect(card, effect, Duration::EndOfTurn).unwrap();
    };
    start(&mut s, Continuous::Layer(permanent, flying));
    let set = s.permanents();
    s.start_effect_on_set(card, set, &[haste], Duration::EndOfTurn)
        .unwrap();
    for effect in [
        Continuous::Move(this, MoveReplacement::ExileInsteadOfGraveyard),
        Continuous::Rule(Subject::Object(this), rule),
        Continuous::RuleBy(Subject::Object(this), rule, 2),
        Continuous::Regeneration(permanent, None),
        Continuous::EntryChoice(permanent, Copiable::of_card(card)),
        Continuous::NextTimeOf(permanent, OneTime::AdaptAsBare),
        // The stack is both what each of these affects and what it names.
        Continuous::RuleWith(this, rule, this),
        Continuous::TurnFact(on, TurnFact::GrantTriggered(this, card, 0)),
        Continuous::TurnFact(on, TurnFact::Damaged(this)),
    ] {
        start(&mut s, effect);
    }
    s.note_exiled_mana_value(this, two).unwrap();

    let [stack, one] = split(&mut s, stack);
    assert!(s.memos(stack.slot).iter().count() >= 14);
    assert!(s.memos(stack.slot) == s.memos(one.slot));
    assert_eq!(s.trackers(stack.slot), s.trackers(one.slot));
    for tracker in Tracker::ALL {
        assert!(s.tracked(tracker, one.slot), "{tracker:?}");
    }
    for &kind in CounterKind::ALL {
        let on = |token: ObjectRef<Large>| s.counters_of(token.slot, kind);
        assert_eq!([on(stack), on(one)], [2, 2], "{kind:?}");
    }
    // Three entries name the stack beside being on it, and one more notes a mana value.
    let whats = |token: ObjectRef<Large>| -> Vec<_> {
        let effects = s.effects_on(token.slot);
        effects.iter().map(|(_, what, _)| what).collect()
    };
    assert_eq!([whats(stack).len(), whats(one).len()], [15, 15]);
    assert_eq!(whats(stack)[..14], whats(one)[..14]);
    assert_eq!(s.greatest_exiled(stack), s.greatest_exiled(one));
    assert_eq!(s.greatest_exiled(one), two);
}

#[test]
fn an_object_linked_to_each_token_of_a_stack_is_linked_to_one_split_off() {
    // The kinds in which an object is linked to one other at most.
    let to_one = [
        LinkKind::ExiledUntil,
        LinkKind::PutOntoBattlefieldWith,
        LinkKind::LastChosen,
        LinkKind::Buried,
        LinkKind::SacrificedWith,
        LinkKind::SoleTarget,
        LinkKind::ExiledFaceDown,
        LinkKind::EncodedOn,
        LinkKind::ExiledCombatCast,
        LinkKind::Haunts,
    ];
    let to_each = [
        LinkKind::ExiledWith,
        LinkKind::AssimilatedWith,
        LinkKind::CounterPutBy,
        LinkKind::Convoked,
        LinkKind::ExiledFor,
        LinkKind::WasAttachedTo,
        LinkKind::ChosenAsEntered,
        LinkKind::Crewed,
        LinkKind::Mounted,
        LinkKind::CrewOf,
        LinkKind::TappedToPay,
        LinkKind::Damaged,
        LinkKind::DiedDamaged,
        LinkKind::DamagedThisGame,
        LinkKind::PhasedOutWith,
        LinkKind::ResolvingTarget,
    ];
    let zones = [
        Zone::Battlefield,
        Zone::Exile,
        Zone::Graveyard,
        Zone::Stack,
        Zone::Hand,
    ];
    for (kinds, each) in [(&to_one[..], false), (&to_each[..], true)] {
        for &kind in kinds {
            let (_, mut s, stack) = three();
            let linked = s.library(Seat::P1)[0];
            let memo = Memo::linked(kind, s.object_ref(stack));
            let zone = zones.into_iter().find(|&zone| memo.held_in(zone));
            s.object_mut(linked).zone = zone.expect("a zone where an object has the link");
            s.remember(linked, memo).unwrap();
            let [stack, one] = split(&mut s, stack);
            assert!(s.linked(kind, stack).contains(linked), "{kind:?}");
            assert_eq!(s.linked(kind, one).contains(linked), each, "{kind:?}");
        }
    }
}

#[test]
fn an_effect_that_names_each_token_of_a_stack_names_one_split_off() {
    let (t, mut s, stack) = three();
    let (card, player) = (LargeCardIx::FIRST, Affects::Player(Seat::P1));
    let this = s.object_ref(stack);
    let rule = t.rule_id(&LOYALTY).unwrap();
    let n = 2;
    let to_each = [
        Continuous::DamageSource(Seat::P0, this),
        Continuous::DamageToPlayer(Seat::P1, this, n, n),
        Continuous::DamageBy(this, n),
        Continuous::ControlledDamageBy(Seat::P0, this, n),
        Continuous::PlayerRuleWith(Seat::P1, rule, this),
    ]
    .into_iter()
    .chain(
        [
            TurnFact::DamageTakenFrom(this, n),
            TurnFact::EnteredWithAbility(this, card, 0),
            TurnFact::Enlisted(this),
            TurnFact::HadToAttack(this),
            TurnFact::Blocked(this, Seat::P0),
            TurnFact::CouldAttack(this),
            TurnFact::TurnedUp(this),
            TurnFact::Regenerated(this, n),
            TurnFact::WasBlocked(this),
            TurnFact::Damaged(this),
            TurnFact::MarkedBy(this, n),
            TurnFact::ActionTaken(this, card, 0),
            TurnFact::GrantTriggered(this, card, 0),
            TurnFact::PermanentDamagedBy(this, 0, n),
        ]
        .map(|fact| Continuous::TurnFact(player, fact)),
    );
    // Each is one note about all the creatures or sources there were, or one permission.
    let to_one = [
        Continuous::TurnFact(player, TurnFact::Attacked(this, Seat::P1, n)),
        Continuous::TurnFact(player, TurnFact::PlayerDamagedBy(this, 0, n)),
        Continuous::CastOncePerType(Seat::P0, this),
    ];
    let cases = (to_each.map(|effect| (effect, true))).chain(to_one.map(|effect| (effect, false)));
    for (effect, each) in cases {
        let mut s = s.clone();
        s.start_effect_unmerged(card, effect, Duration::Indefinite)
            .unwrap();
        let [_, one] = split(&mut s, stack);
        let named = s.named_by_effects().contains(one.slot);
        assert_eq!(named, each, "{effect:?}");
    }
}

#[test]
fn a_token_split_between_two_effects_joins_its_stack_again() {
    let (_, mut s, stack) = three();
    let card = LargeCardIx::FIRST;
    let permanent = s.permanent(s.object_ref(stack)).unwrap();
    let alone = Continuous::Layer(permanent, LayerChange::AddKeywords(Keywords::FLYING));
    s.start_effect(card, alone, Duration::EndOfTurn).unwrap();
    let set = s.permanents();
    let haste = [LayerChange::AddKeywords(Keywords::HASTE)];
    s.start_effect_on_set(card, set, &haste, Duration::EndOfTurn)
        .unwrap();
    split(&mut s, stack);
    assert_eq!(s.battlefield().len(), 2);
    merge(&mut s);
    assert_eq!(s.battlefield().len(), 1);
    assert_eq!(s.multiplicity(stack), 3);
}

/// Two tokens, each with haste for as long as a permanent remains on the battlefield.
fn held_by(two_holders: bool) -> State<Large> {
    let (t, mut s) = dealt_large();
    let card = LargeCardIx::FIRST;
    let mut token = |s: &mut State<Large>, owner| {
        make_battlefield_stack(&t, s, owner, 1, Copiable::of_card(card))
    };
    let tokens = [Seat::P0; 2].map(|owner| token(&mut s, owner));
    let holders = [Seat::P1; 2].map(|owner| token(&mut s, owner));
    for (i, token) in tokens.into_iter().enumerate() {
        let holder = holders[if two_holders { i } else { 0 }];
        let [token, holder] =
            [token, holder].map(|slot| s.permanent(s.object_ref(slot)).unwrap());
        let haste = Continuous::Layer(token, LayerChange::AddKeywords(Keywords::HASTE));
        s.start_bound(holder, card, haste, Duration::WhileSourceHere)
            .unwrap();
    }
    s
}

#[test]
fn tokens_merge_only_when_one_permanent_holds_their_effects() {
    for (two_holders, left) in [(false, 1), (true, 2)] {
        let mut s = held_by(two_holders);
        merge(&mut s);
        let mine = s.zone(ZoneKey::Of(Seat::P0, Zone::Battlefield));
        assert_eq!(mine.count(), left, "two holders: {two_holders}");
        assert_eq!(s.count_objects(mine), 2);
    }
}

#[test]
fn a_token_that_an_effect_names_joins_no_stack() {
    let (_, mut s, stack) = three();
    split(&mut s, stack);
    let named = Continuous::CastOncePerType(Seat::P0, s.object_ref(stack));
    s.start_effect(LargeCardIx::FIRST, named, Duration::EndOfTurn)
        .unwrap();
    merge(&mut s);
    assert_eq!(s.battlefield().len(), 2);
}
