//! A token taken off a stack is alike with the tokens that stay, in all that the state says of it
//! or names it in, and two tokens join in one stack only when they are alike in the same things.

use super::*;
use crate::PlayerSet;
use crate::effects::damage_sources::TurnFact;
use crate::effects::{Affects, MoveReplacement, OneTime, Subject};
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
        Memo::Cast(0),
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
    assert_eq!(s.memos(stack.slot), s.memos(one.slot));
    assert_eq!(s.trackers(stack.slot), s.trackers(one.slot));
    for tracker in Tracker::ALL {
        assert!(s.tracked(tracker, one.slot), "{tracker:?}");
    }
    for &kind in CounterKind::ALL {
        let on = |token: ObjectRef<Large>| s.counters_of(token.slot, kind);
        assert_eq!([on(stack), on(one)], [2, 2], "{kind:?}");
    }
    assert!(s.effects_on(one.slot).iter().count() >= 12);
    assert_eq!(s.effects_on(stack.slot), s.effects_on(one.slot));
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
    let (t, s, stack) = three();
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
            TurnFact::MarkedBy(this, n, crate::stacks::StackCount::default()),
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
    let token = |s: &mut State<Large>, owner| {
        make_battlefield_stack(&t, s, owner, 1, Copiable::of_card(card))
    };
    let tokens = [Seat::P0; 2].map(|owner| token(&mut s, owner));
    let holders = [Seat::P1; 2].map(|owner| token(&mut s, owner));
    for (i, token) in tokens.into_iter().enumerate() {
        let holder = holders[if two_holders { i } else { 0 }];
        let [token, holder] = [token, holder].map(|slot| s.permanent(s.object_ref(slot)).unwrap());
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
        assert_eq!(s.each_token(mine).count(), 2);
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

#[test]
fn splitting_a_stack_twice_renumbers_and_orders_grant_rows_by_position() {
    use crate::object::{AbilityMask, GrantRow, GrantSource};
    use vellum_card::{GrantIx, Words};

    let (t, mut s, stack) = three();
    let card = LargeCardIx::FIRST;
    let other = make_battlefield_stack(&t, &mut s, Seat::P0, 1, Copiable::of_card(card));

    let stack_perm = s.permanent(s.object_ref(stack)).unwrap();
    let other_perm = s.permanent(s.object_ref(other)).unwrap();
    // Layer effect 0 on the stack (not a grant), effect 1 granting to the stack,
    // and effect 2 granting to another permanent after it.
    s.start_effect(
        card,
        Continuous::Layer(stack_perm, LayerChange::AddKeywords(Keywords::HASTE)),
        Duration::EndOfTurn,
    )
    .unwrap();
    s.start_effect(
        card,
        Continuous::Layer(
            stack_perm,
            LayerChange::Grant(GrantIx::new(0), Words::default()),
        ),
        Duration::EndOfTurn,
    )
    .unwrap();
    s.start_effect(
        card,
        Continuous::Layer(
            other_perm,
            LayerChange::Grant(GrantIx::new(0), Words::default()),
        ),
        Duration::EndOfTurn,
    )
    .unwrap();

    // Seed the grant table as a layer refresh would.
    let stack_pos = s.battlefield_position(stack).unwrap();
    let other_pos = s.battlefield_position(other).unwrap();
    let mut r = s.rederive().unwrap();
    r.clear_grants();
    let k_stack = r
        .add_grant(GrantRow {
            card,
            grant: GrantIx::new(0),
            source: GrantSource::Effect(1),
        })
        .unwrap();
    let k_other = r
        .add_grant(GrantRow {
            card,
            grant: GrantIx::new(0),
            source: GrantSource::Effect(2),
        })
        .unwrap();
    r.results()[stack_pos].granted = r.results()[stack_pos].granted.with_row(k_stack).unwrap();
    r.results()[other_pos].granted = r.results()[other_pos].granted.with_row(k_other).unwrap();
    r.resume();

    // Split 3 -> 2 + 1 (first), then 2 -> 1 + 1 (second).
    let [stack_ref, first] = split(&mut s, stack);
    let [_, second] = split(&mut s, stack_ref.slot);

    // `Effects::split` inserts the second copy right after `stack`, so layer effects are:
    //   0: Haste(stack), 1: Haste(second), 2: Haste(first),
    //   3: Grant(stack), 4: Grant(second), 5: Grant(first),
    //   6: Grant(other).
    // `Apply::key` breaks same-timestamp ties by battlefield position (`stack`, `first`, `second`).
    assert_eq!(
        s.grant_rows(),
        &[
            GrantRow {
                card,
                grant: GrantIx::new(0),
                source: GrantSource::Effect(3),
            },
            GrantRow {
                card,
                grant: GrantIx::new(0),
                source: GrantSource::Effect(5),
            },
            GrantRow {
                card,
                grant: GrantIx::new(0),
                source: GrantSource::Effect(4),
            },
            GrantRow {
                card,
                grant: GrantIx::new(0),
                source: GrantSource::Effect(6),
            },
        ],
    );
    assert_eq!(s.derived(stack_ref.slot).granted.bits(), 1 << 0);
    assert_eq!(s.derived(first.slot).granted.bits(), 1 << 1);
    assert_eq!(s.derived(second.slot).granted.bits(), 1 << 2);
    assert_eq!(s.derived(other).granted.bits(), 1 << 3);
}

#[test]
fn stacked_token_split_places_peeled_before_rest() {
    let (t, mut s, stack) = three();
    let other = make_battlefield_stack(
        &t,
        &mut s,
        Seat::P0,
        1,
        Copiable::of_card(LargeCardIx::FIRST),
    );
    let first = s.split_token_first(&mut Sink::off(), stack, 1).unwrap();
    let second = s.split_token_first(&mut Sink::off(), stack, 1).unwrap();

    assert_eq!(s.battlefield(), &[first, second, stack, other]);
    for (i, &slot) in s.battlefield().iter().enumerate() {
        assert_eq!(s.battlefield_position(slot), Some(i));
    }
}

#[test]
fn named_ignores_stale_delayed_trigger_ref_after_slot_reuse() {
    use crate::state::{AbilityController, DelayedTrigger, TriggeredAbility};

    let (t, mut s, stack) = three();
    let old_slot = s.split_token_first(&mut Sink::off(), stack, 1).unwrap();
    let old_ref = s.object_ref(old_slot);
    let source = s.object_ref(s.battlefield()[0]);
    let of = AbilityRef {
        source: Some(source),
        card: LargeCardIx::FIRST,
        face: FaceIx::of_index(0),
        ability: TriggeredAbility::own(vellum_card::AbilityIx::new(0)),
        controller: AbilityController::default(),
    };
    s.delayed.push(DelayedTrigger {
        of,
        info: TriggerInfo::new(Some(old_ref), Seat::P0, 0),
        turn: None,
    });
    assert!(s.named().contains(old_slot));

    // The peeled token ceases to exist and a new token is peeled into the same pool slot.
    s.cease_to_exist(old_slot).unwrap();
    s.flags.derived_dirty = false;
    let reused_slot = s.split_token_first(&mut Sink::off(), stack, 1).unwrap();
    assert_eq!(reused_slot, old_slot);
    assert_ne!(s.object_ref(reused_slot).incarnation, old_ref.incarnation);
    assert!(!s.named().contains(reused_slot));
    let _ = t;
}

#[test]
fn named_ignores_stale_memo_link_after_slot_reuse() {
    let (t, mut s, stack) = three();
    let old_slot = s.split_token_first(&mut Sink::off(), stack, 1).unwrap();
    let old_ref = s.object_ref(old_slot);
    let holder = s.library(Seat::P0)[0];
    s.move_object(&mut Sink::off(), holder, Zone::Exile, Place::Top)
        .unwrap();
    s.remember(holder, Memo::linked(LinkKind::Haunts, old_ref))
        .unwrap();
    assert!(s.named().contains(old_slot));

    s.cease_to_exist(old_slot).unwrap();
    s.flags.derived_dirty = false;
    let reused_slot = s.split_token_first(&mut Sink::off(), stack, 1).unwrap();
    assert_eq!(reused_slot, old_slot);
    assert_ne!(s.object_ref(reused_slot).incarnation, old_ref.incarnation);
    assert!(!s.named().contains(reused_slot));
    let _ = t;
}

#[test]
fn same_signature_ignores_grant_row_indices_for_same_grant() {
    use crate::Layout;
    use crate::object::{AbilityMask, GrantRow, GrantSource};
    use vellum_card::GrantIx;

    let (t, mut s, stack) = three();
    let first = s.split_token_first(&mut Sink::off(), stack, 1).unwrap();
    let row0 = GrantRow {
        card: LargeCardIx::FIRST,
        grant: GrantIx::new(0),
        source: GrantSource::Permanent(stack),
    };
    let row1 = GrantRow {
        card: LargeCardIx::FIRST,
        grant: GrantIx::new(0),
        source: GrantSource::Permanent(first),
    };
    let row2 = GrantRow {
        card: LargeCardIx::FIRST,
        grant: GrantIx::new(1),
        source: GrantSource::Permanent(first),
    };
    s.grants.rows.push(row0);
    s.grants.rows.push(row1);
    s.grants.rows.push(row2);

    let stack_pos = s.battlefield_position(stack).unwrap();
    let first_pos = s.battlefield_position(first).unwrap();
    s.derived[stack_pos].granted = <Large as Layout>::AbilityMask::default()
        .with_row(0)
        .unwrap();
    s.derived[first_pos].granted = <Large as Layout>::AbilityMask::default()
        .with_row(1)
        .unwrap();
    assert!(s.same_signature(stack, first));

    s.derived[first_pos].granted = <Large as Layout>::AbilityMask::default()
        .with_row(2)
        .unwrap();
    assert!(!s.same_signature(stack, first));
    let _ = t;
}
