//! Unit tests for copy-on-write token stacks, batched triggers, relayout rejection,
//! hashing stability, and invariants.

use std::hash::{DefaultHasher, Hash, Hasher};

use vellum_card::definition::Shape;
use vellum_card::effect::build::permanents;
use vellum_card::{
    Ability, CardDef, Condition, CounterKind, Effect, Face, FaceIx, Filter, Keywords, Objects,
    SpecIx, Types, Zone,
};

use super::{Batch, MAX_MULTIPLICITY, StackCount, TokenMultiplicity, TriggerBatch};
use crate::bitboard::Bitboard;
use crate::copiable::additions::Addition;
use crate::effects::{Continuous, LayerChange};
use crate::event::{Event, Sink};
use crate::fit::Misfit;
use crate::format::Format;
use crate::ids::{CardId, LargeCardIx, LargeSlot, Seat, Slot, SlotId};
use crate::layout::{Large, Small};
use crate::memos::{Link, Memo};
use crate::object::Derived;
use crate::profile::Profile;
use crate::query::Copiable;
use crate::rule_changes::fixtures::LOYALTY;
use crate::stack::{AbilityRef, PendingTrigger, StackEntry, StackItem, Target, TriggerInfo};
use crate::state::{State, ZoneKey};
use crate::store::Duration;
use crate::table::{CardTable, GameTable};
use crate::trackers::Tracker;
use crate::zone::Place;

mod alike;
mod words;

static BEAR: CardDef = CardDef {
    name: "Test Bear",
    shape: Shape::Single,
    faces: &[Face {
        name: "Test Bear",
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// A planeswalker whose abilities read the `EnteredThisTurn` and `AttackedThisTurn` trackers, so
/// that a game with it in the deck is allowed to keep both (the invariant check rejects a
/// tracker that no card of the game reads).
static WALKER: CardDef = CardDef {
    name: "Test Walker",
    shape: Shape::Single,
    faces: &[Face {
        name: "Test Walker",
        types: Types::PLANESWALKER,
        loyalty: Some(3),
        abilities: &[
            Ability::rule_change(&LOYALTY).only_if(&Condition::EnteredThisTurn(Objects::This)),
            Ability::loyalty(1).effect(&Effect::Untap(permanents(Filter::AttackedThisTurn))),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static TEST_CARDS: CardTable = CardTable::new(&[&BEAR, &WALKER]);

fn dealt_large() -> (GameTable, State<Large>) {
    let deck: &[(u8, &str)] = &[(59, "Test Bear"), (1, "Test Walker")];
    let t = GameTable::new(Format::CONSTRUCTED, &TEST_CARDS, [deck, deck]).unwrap();
    let s = State::<Small>::new(&t, 11, Profile::EXACT).unwrap();
    (t, s.widen())
}

fn free_pool_slot(s: &State<Large>) -> LargeSlot {
    LargeSlot::pool()
        .find(|&slot| s.object(slot).zone() == Zone::Nowhere)
        .expect("free pool slot")
}

fn make_battlefield_stack(
    t: &GameTable,
    s: &mut State<Large>,
    owner: Seat,
    count: u64,
    what: Copiable<Large>,
) -> LargeSlot {
    let slot = free_pool_slot(s);
    s.make_token_stack(t, slot, owner, what, count).unwrap();
    s.move_object(&mut Sink::off(), slot, Zone::Battlefield, Place::Top)
        .unwrap();
    let bf_idx = s.battlefield_position(slot).unwrap();
    s.derived[bf_idx] = Derived {
        power: 2,
        toughness: 2,
        types: Types::CREATURE,
        controller: owner,
        ..Derived::default()
    };
    s.flags.derived_dirty = false;
    slot
}

fn hash_of<T: Hash>(value: &T) -> u64 {
    let mut h = DefaultHasher::new();
    value.hash(&mut h);
    h.finish()
}

#[test]
fn make_token_stack_counts_one_million_in_one_large_slot() {
    let (t, mut s) = dealt_large();
    let card = LargeCardIx::FIRST;
    let slot = make_battlefield_stack(&t, &mut s, Seat::P0, 1_000_000, Copiable::of_card(card));

    assert!(s.has_stacks());
    assert_eq!(s.battlefield().len(), 1);
    assert_eq!(s.multiplicity(slot), 1_000_000);

    let bf_bits = s.zone(ZoneKey::Of(Seat::P0, Zone::Battlefield));
    assert_eq!(bf_bits.count(), 1);
    assert_eq!(s.each_token(bf_bits).count(), 1_000_000);
    assert_eq!(s.each_token(bf_bits).sum(|_| 1), 1_000_000);
    assert_eq!(s.each_token(bf_bits).sum(|_| 3), 3_000_000);
    s.check_invariants(&t).unwrap();

    // Small rejects any token stack with count > 1.
    let mut small = State::<Small>::new(&t, 11, Profile::EXACT).unwrap();
    let small_slot = Slot::pool()
        .find(|&sl| small.object(sl).zone() == Zone::Nowhere)
        .unwrap();
    assert!(
        small
            .make_token_stack(
                &t,
                small_slot,
                Seat::P0,
                Copiable::of_card(CardId::FIRST),
                2
            )
            .is_err()
    );
    assert!(!small.has_stacks());
}

/// Each token of a stack that dealt a permanent damage dealt it, so one that is split off, as one
/// that becomes equipped is, still did, and so did those that are left.
#[test]
fn a_token_split_off_a_stack_dealt_the_damage_the_stack_dealt() {
    let (t, mut s) = dealt_large();
    let what = Copiable::of_card(LargeCardIx::FIRST);
    let dealers = make_battlefield_stack(&t, &mut s, Seat::P0, 3, what);
    let damaged = make_battlefield_stack(&t, &mut s, Seat::P1, 1, what);
    s.remember_damaged_by(damaged, s.object_ref(dealers))
        .unwrap();
    let split = (s.split_token_stack(&mut Sink::recording(), dealers, 1)).unwrap();
    for dealer in [dealers, split] {
        let of = s.linked(crate::memos::LinkKind::Damaged, s.object_ref(dealer));
        assert!(of.contains(damaged));
    }
}

#[test]
fn a_token_split_off_keeps_what_the_stack_damaged_this_game() {
    let (t, mut s) = dealt_large();
    let what = Copiable::of_card(LargeCardIx::FIRST);
    let dealers = make_battlefield_stack(&t, &mut s, Seat::P0, 3, what);
    let damaged = make_battlefield_stack(&t, &mut s, Seat::P1, 1, what);
    s.remember_damaged_this_game(damaged, s.object_ref(dealers))
        .unwrap();
    let split = (s.split_token_stack(&mut Sink::recording(), dealers, 1)).unwrap();
    for dealer in [dealers, split] {
        let of = s.linked(
            crate::memos::LinkKind::DamagedThisGame,
            s.object_ref(dealer),
        );
        assert!(of.contains(damaged));
    }
}

/// A token split off a stack is granted its ability by the same permanent, and one split off a
/// stack that grants the ability granted it as the stack did.
#[test]
fn a_token_split_off_keeps_which_granted_abilities_triggered() {
    let (t, mut s) = dealt_large();
    let card = LargeCardIx::FIRST;
    let what = Copiable::of_card(card);
    let granters = make_battlefield_stack(&t, &mut s, Seat::P0, 2, what);
    let holders = make_battlefield_stack(&t, &mut s, Seat::P1, 2, what);
    s.note_grant_triggered(holders, s.object_ref(granters), card, 0)
        .unwrap();
    let granter = (s.split_token_stack(&mut Sink::recording(), granters, 1)).unwrap();
    let holder = (s.split_token_stack(&mut Sink::recording(), holders, 1)).unwrap();
    for holder in [holders, holder] {
        for granter in [granters, granter] {
            let of = s.object_ref(granter);
            assert_eq!(s.grant_triggered_this_turn(holder, of, card, 0), 1);
        }
    }
}

#[test]
fn split_token_stack_preserves_all_stores_and_invariants() {
    let (t, mut s) = dealt_large();
    let card = LargeCardIx::FIRST;
    // Build a token copy with an addition so `Continuous::Copy` is attached via `Affects::Object`.
    let what = Copiable::of_card(card)
        .with_addition(Addition::every_ability(card, FaceIx::FRONT))
        .unwrap();
    let slot = make_battlefield_stack(&t, &mut s, Seat::P0, 1_000_000, what);

    // Add a LockedIn set effect, an Affects::Object layer effect, a memo, a tracker, and counters.
    let locked_set = s.permanents();
    s.start_effect_on_set(
        card,
        locked_set,
        &[LayerChange::AddKeywords(Keywords::HASTE)],
        Duration::EndOfTurn,
    )
    .unwrap();
    let perm = s.permanent(s.object_ref(slot)).unwrap();
    s.start_effect(
        card,
        Continuous::Layer(perm, LayerChange::AddKeywords(Keywords::FLYING)),
        Duration::EndOfTurn,
    )
    .unwrap();
    s.remember(slot, Memo::X(7)).unwrap();
    s.trackers.set(Tracker::EnteredThisTurn, slot, true);
    s.trackers.set(Tracker::AttackedThisTurn, slot, true);
    let obj = s.current(s.object_ref(slot)).unwrap();
    let _ = s.add_counters(obj, CounterKind::PlusOne, 3, false).unwrap();
    let _ = s.add_counters(obj, CounterKind::Charge, 4, false).unwrap();
    // Each token of a stack that dealt damage this turn dealt it.
    assert!(s.note_damage_source(Seat::P0, s.object_ref(slot)).unwrap());
    let dealer = s.object_ref(slot);
    // The tokens that deal damage as creatures one at a time are others each time, up to all.
    let mut dealt =
        |n, creatures| (s.note_damage_to_player(dealer, Seat::P1, n, creatures)).unwrap();
    assert_eq!([dealt(1, 0), dealt(1, 1), dealt(3, 2)], [0, 1, 2]);
    assert_eq!([dealt(0, 1_000_000), dealt(0, 1)], [999_997, 0]);
    s.note_damage_by(dealer, 4).unwrap();
    s.note_damage_by(dealer, 5).unwrap();
    s.flags.derived_dirty = false;

    let mut sink = Sink::recording();
    let new_slot = s.split_token_stack(&mut sink, slot, 1).unwrap();
    assert_ne!(new_slot, slot);
    assert!(s.was_damage_source(s.object_ref(slot)));
    assert!(s.was_damage_source(s.object_ref(new_slot)));
    for token in [slot, new_slot] {
        assert_eq!(s.damage_dealt_to(s.object_ref(token), Seat::P1), 5);
        assert_eq!(s.damage_dealt_to(s.object_ref(token), Seat::P0), 0);
        let again = s.object_ref(token);
        assert_eq!(s.note_damage_to_player(again, Seat::P1, 0, 1).unwrap(), 0);
        assert_eq!(s.damage_dealt_by(s.object_ref(token)), 9);
    }
    assert_eq!(s.multiplicity(slot), 999_999);
    assert_eq!(s.multiplicity(new_slot), 1);
    assert!(s.stacked.contains(slot));
    assert!(!s.stacked.contains(new_slot));

    let bf_bits = s.zone(ZoneKey::Of(Seat::P0, Zone::Battlefield));
    assert_eq!(bf_bits.count(), 2);
    assert_eq!(s.each_token(bf_bits).count(), 1_000_000);

    // Knowledge copied.
    assert!(s.knows(Seat::P0, new_slot));
    assert!(s.knows(Seat::P1, new_slot));

    // Trackers copied.
    assert!(s.tracked(Tracker::EnteredThisTurn, new_slot));
    assert!(s.tracked(Tracker::AttackedThisTurn, new_slot));
    // No card of this table reads these trackers, which the invariants reject, so they are
    // cleared once the copy is checked.
    for tracker in [Tracker::EnteredThisTurn, Tracker::AttackedThisTurn] {
        for kept in [slot, new_slot] {
            s.trackers.set(tracker, kept, false);
        }
    }

    // Memos copied.
    assert_eq!(s.x_of(new_slot), 7);

    // Counters (both inline +1/+1 and table Charge) copied.
    assert_eq!(s.counters_of(new_slot, CounterKind::PlusOne), 3);
    assert_eq!(s.counters_of(new_slot, CounterKind::Charge), 4);

    // LockedIn sets and Affects::Object continuous effects (including Copy) copied.
    let effects_on_new: Vec<_> = s.effects_on(new_slot).iter().collect();
    assert_eq!(effects_on_new.len(), 3);
    assert_eq!(s.copiable(new_slot), s.copiable(slot));
    assert!(s.keyed.contains(new_slot));

    // Full invariants pass.
    s.check_invariants(&t).unwrap();

    // Splitting again into two stacks keeps both in `stacked`.
    let split_stack = s.split_token_stack(&mut sink, slot, 500_000).unwrap();
    let split = |to, count| Event::TokenStackSplit {
        from: s.object_ref(slot),
        to: s.object_ref(to),
        multiplicity: StackCount::of(count).unwrap(),
    };
    assert_eq!(
        sink.events(),
        &[split(new_slot, 1), split(split_stack, 500_000)]
    );
    assert!(sink.events().iter().all(|event| event.kind().is_none()));
    assert_eq!(s.multiplicity(slot), 499_999);
    assert_eq!(s.multiplicity(split_stack), 500_000);
    assert!(s.stacked.contains(slot));
    assert!(s.stacked.contains(split_stack));
    assert_eq!(
        s.each_token(s.zone(ZoneKey::Of(Seat::P0, Zone::Battlefield)))
            .count(),
        1_000_000
    );
    s.check_invariants(&t).unwrap();
}

#[test]
fn coalesce_token_stacks_merges_identical_and_frees_pool_slot() {
    let (t, mut s) = dealt_large();
    let card = LargeCardIx::FIRST;
    let slot_a = make_battlefield_stack(&t, &mut s, Seat::P0, 400_000, Copiable::of_card(card));
    let slot_b = s
        .split_token_stack(&mut Sink::off(), slot_a, 150_000)
        .unwrap();
    let slot_c = s.split_token_stack(&mut Sink::off(), slot_a, 1).unwrap();

    assert_eq!(s.battlefield().len(), 3);
    assert_eq!(s.object(slot_b).zone(), Zone::Battlefield);
    assert_eq!(s.object(slot_c).zone(), Zone::Battlefield);

    // Create a fourth token with a different timestamp — must NOT merge.
    let slot_diff_ts = make_battlefield_stack(&t, &mut s, Seat::P0, 5, Copiable::of_card(card));
    assert_ne!(
        s.object(slot_a).timestamp(),
        s.object(slot_diff_ts).timestamp()
    );

    s.coalesce_token_stacks(|_, _| true);

    assert_eq!(s.battlefield().len(), 2);
    assert_eq!(s.multiplicity(slot_a), 400_000);
    assert_eq!(s.multiplicity(slot_diff_ts), 5);
    // Freed pool slots returned to Zone::Nowhere with multiplicity reset to 1.
    assert_eq!(s.object(slot_b).zone(), Zone::Nowhere);
    assert_eq!(s.object(slot_c).zone(), Zone::Nowhere);
    assert_eq!(s.multiplicity(slot_b), 1);
    assert_eq!(s.multiplicity(slot_c), 1);
    s.check_invariants(&t).unwrap();
}

#[test]
fn coalesce_token_stacks_skips_tokens_rejected_by_predicate() {
    let (t, mut s) = dealt_large();
    let card = LargeCardIx::FIRST;
    let slot_a = make_battlefield_stack(&t, &mut s, Seat::P0, 2, Copiable::of_card(card));
    let slot_b = s.split_token_stack(&mut Sink::off(), slot_a, 1).unwrap();
    assert_eq!(s.battlefield().len(), 2);

    s.coalesce_token_stacks(|_, _| false);

    assert_eq!(s.battlefield().len(), 2);
    assert_eq!(s.multiplicity(slot_a), 1);
    assert_eq!(s.multiplicity(slot_b), 1);
    s.check_invariants(&t).unwrap();
}

#[test]
fn coalesce_tokens_merges_across_timestamps_when_policy_allows() {
    let (t, mut s) = dealt_large();
    let card = LargeCardIx::FIRST;
    let slot_a = make_battlefield_stack(&t, &mut s, Seat::P0, 1, Copiable::of_card(card));
    let slot_b = make_battlefield_stack(&t, &mut s, Seat::P0, 1, Copiable::of_card(card));
    assert_ne!(s.object(slot_a).timestamp(), s.object(slot_b).timestamp());

    s.coalesce_tokens(|_, _| crate::stacks::TokenMerge::AnyTimestamp);

    assert_eq!(s.battlefield().len(), 1);
    assert_eq!(s.multiplicity(slot_a), 2);
    assert_eq!(s.object(slot_b).zone(), Zone::Nowhere);
    s.check_invariants(&t).unwrap();
}

#[test]
fn try_relayout_small_rejects_stacked_tokens_and_batched_triggers() {
    let (t, mut s) = dealt_large();
    let card = LargeCardIx::FIRST;
    let slot = make_battlefield_stack(&t, &mut s, Seat::P0, 10, Copiable::of_card(card));

    assert_eq!(s.try_relayout::<Small>(&t), Err(Misfit::TokenStack));

    // Moving the token off the battlefield resets multiplicity to 1 so Small fits again.
    s.move_object(&mut Sink::off(), slot, Zone::Graveyard, Place::Top)
        .unwrap();
    s.flags.derived_dirty = false;
    assert!(!s.has_stacks());
    assert!(s.try_relayout::<Small>(&t).is_ok());

    // Batched PendingTrigger rejects Small relayout.
    let mut tr = PendingTrigger::<Large> {
        of: AbilityRef::default(),
        info: TriggerInfo::default(),
        words: None,
        batch: Batch::of(5, false).unwrap(),
    };
    s.queue_trigger(tr).unwrap();
    assert_eq!(s.try_relayout::<Small>(&t), Err(Misfit::BatchedTrigger));
    s.take_trigger(0);

    // per_member == true with count == 1 also rejects Small relayout.
    tr.batch = Batch::of(1, true).unwrap();
    s.queue_trigger(tr).unwrap();
    assert_eq!(s.try_relayout::<Small>(&t), Err(Misfit::BatchedTrigger));
    s.take_trigger(0);
    assert!(s.try_relayout::<Small>(&t).is_ok());

    // Batched StackEntry rejects Small relayout.
    let mut entry = StackEntry::<Large>::new(StackItem::Triggered {
        of: AbilityRef::default(),
        info: TriggerInfo::default(),
    });
    entry.batch = Batch::of(3, false).unwrap();
    s.put_on_stack(&mut Sink::off(), entry).unwrap();
    assert_eq!(s.try_relayout::<Small>(&t), Err(Misfit::BatchedTrigger));
    s.take_top_of_stack();
    assert!(s.try_relayout::<Small>(&t).is_ok());
}

#[test]
fn unstacked_hash_unchanged_and_stacked_hash_differs() {
    let (t, mut s1) = dealt_large();
    let card = LargeCardIx::FIRST;
    let slot = make_battlefield_stack(&t, &mut s1, Seat::P0, 1, Copiable::of_card(card));
    let mut s2 = s1.clone();

    assert_eq!(hash_of(&s1), hash_of(&s2));

    // Changing multiplicity to > 1 changes the hash.
    s2.object_mut(slot).multiplicity = StackCount::of(2).unwrap();
    s2.stacked.insert(slot);
    assert_ne!(hash_of(&s1), hash_of(&s2));

    // Signature normalizes multiplicity to 1.
    assert_eq!(s1.signature(slot), s2.signature(slot));
}

fn target_token(s: &mut State<Large>, slot: LargeSlot) {
    let mut entry = StackEntry::<Large>::new(StackItem::Triggered {
        of: AbilityRef::default(),
        info: TriggerInfo::default(),
    });
    entry
        .targets
        .push(Target::object(SpecIx::new(0), s.object_ref(slot)));
    s.put_on_stack(&mut Sink::off(), entry).unwrap();
}

#[test]
fn a_stale_target_does_not_name_a_stack_made_in_its_slot() {
    let (t, mut s) = dealt_large();
    let card = LargeCardIx::FIRST;
    let token = make_battlefield_stack(&t, &mut s, Seat::P0, 1, Copiable::of_card(card));
    target_token(&mut s, token);
    s.move_object(&mut Sink::off(), token, Zone::Exile, Place::Top)
        .unwrap();
    s.cease_to_exist(token).unwrap();
    let stack = make_battlefield_stack(&t, &mut s, Seat::P0, 2, Copiable::of_card(card));
    assert_eq!(stack, token, "the new stack reuses the freed pool slot");
    assert!(
        !s.named().contains(stack),
        "a stale target reference must not name the new stack"
    );
    s.check_invariants(&t).unwrap();
}

#[test]
fn invariants_catch_named_stacked_token() {
    let (t, mut s) = dealt_large();
    let card = LargeCardIx::FIRST;
    let slot = make_battlefield_stack(&t, &mut s, Seat::P0, 5, Copiable::of_card(card));
    s.check_invariants(&t).unwrap();

    // A current target must have been separated from the other tokens.
    target_token(&mut s, slot);
    assert!(s.check_invariants(&t).is_err());
}

#[test]
fn multiplicity_caps_at_i64_max() {
    assert_eq!(StackCount::of(u64::MAX).unwrap().get(), MAX_MULTIPLICITY);
    assert!(StackCount::of(0).is_none());
    assert_eq!(Batch::of(u64::MAX, true).unwrap().count(), MAX_MULTIPLICITY);
    assert!(Batch::of(0, false).is_none());

    let (t, mut s) = dealt_large();
    let card = LargeCardIx::FIRST;
    let a = make_battlefield_stack(
        &t,
        &mut s,
        Seat::P0,
        MAX_MULTIPLICITY,
        Copiable::of_card(card),
    );
    let b = make_battlefield_stack(
        &t,
        &mut s,
        Seat::P0,
        MAX_MULTIPLICITY,
        Copiable::of_card(card),
    );
    let bits = Bitboard::single(a) | Bitboard::single(b);
    assert_eq!(s.each_token(bits).count(), MAX_MULTIPLICITY);
    assert_eq!(s.object(a).face(), FaceIx::FRONT);
}

/// An effect may change an entry's target to an ability above it (see CR 115.7a), so when
/// that ability leaves, from below the top or from the top, the name is repaired as a name of
/// an ability below its entry is: moved down past an entry that left below it, and gone once
/// the ability itself has left.
#[test]
fn a_target_changed_to_an_ability_above_is_repaired_when_it_leaves() {
    use crate::stack::AbilityTarget;

    let (_, mut s) = dealt_large();
    let spec = SpecIx::new(0);
    let naming = |place: Option<usize>| {
        let mut entry = StackEntry::<Large>::new(StackItem::Triggered {
            of: AbilityRef::default(),
            info: TriggerInfo::default(),
        });
        if let Some(place) = place {
            entry.targets.push(Target::ability(spec, place));
        }
        entry
    };
    // The bottom entry names the top one, and the second names the third.
    for place in [Some(3), Some(2), None, None] {
        s.put_on_stack(&mut Sink::off(), naming(place)).unwrap();
    }
    let target = |s: &State<Large>, place: usize| s.stack()[place].targets.as_slice()[0];
    assert!(
        s.take_ability_off_stack(&mut Sink::off(), 2)
            .unwrap()
            .is_some()
    );
    assert_eq!(target(&s, 0).as_ability(), Some(AbilityTarget::At(2)));
    assert_eq!(target(&s, 1).as_ability(), Some(AbilityTarget::Gone));
    assert!(s.take_top_of_stack().is_some());
    assert_eq!(target(&s, 0).as_ability(), Some(AbilityTarget::Gone));
}

/// A delayed trigger that names a token which has since ceased to exist (as a return "until"
/// something happens outlives the token it exiled) names that incarnation only: a stack of
/// tokens made later in the same pool slot keeps the invariants. In a four-player game, a stack
/// of new tokens landed in such a slot, and the stacked-token invariant failed.
#[test]
fn a_stale_delayed_trigger_does_not_name_a_stack_made_in_its_slot() {
    let (t, mut s) = dealt_large();
    let card = LargeCardIx::FIRST;
    let token = make_battlefield_stack(&t, &mut s, Seat::P0, 1, Copiable::of_card(card));
    s.delay_trigger(
        &mut Sink::off(),
        AbilityRef::default(),
        0,
        Bitboard::single(token),
        None,
    )
    .unwrap();
    s.move_object(&mut Sink::off(), token, Zone::Exile, Place::Top)
        .unwrap();
    s.cease_to_exist(token).unwrap();
    let stack = make_battlefield_stack(&t, &mut s, Seat::P0, 2, Copiable::of_card(card));
    assert_eq!(stack, token, "the new stack reuses the freed pool slot");
    s.check_invariants(&t).unwrap();
}

/// A delayed trigger carrying a group of objects (`carried_objects`) names each object by
/// incarnation: when one token in the group ceases to exist and a new stack of tokens reuses
/// its pool slot, the stale `carried_objects` row does not name the new stack.
#[test]
fn a_stale_carried_object_does_not_name_a_stack_made_in_its_slot() {
    let (t, mut s) = dealt_large();
    let card = LargeCardIx::FIRST;
    let first = make_battlefield_stack(&t, &mut s, Seat::P0, 1, Copiable::of_card(card));
    let second = make_battlefield_stack(&t, &mut s, Seat::P0, 1, Copiable::of_card(card));
    let mut group = Bitboard::single(first);
    group.insert(second);
    s.delay_trigger(&mut Sink::off(), AbilityRef::default(), 0, group, None)
        .unwrap();
    let info = s.delayed()[0].info;
    assert_eq!(s.carried_group(info), group);
    s.move_object(&mut Sink::off(), second, Zone::Exile, Place::Top)
        .unwrap();
    s.cease_to_exist(second).unwrap();
    let stack = make_battlefield_stack(&t, &mut s, Seat::P0, 2, Copiable::of_card(card));
    assert_eq!(stack, second, "the new stack reuses the freed pool slot");
    assert_eq!(s.carried_group(info), Bitboard::single(first));
    s.check_invariants(&t).unwrap();
}

/// A creature remembers a token it was blocking after that token has left. In a four-player game
/// a stack of new tokens landed in the pool slot of such a token, and the stacked-token invariant
/// failed. A memo that names a token still there does need it represented by itself.
#[test]
fn a_memo_of_a_departed_token_does_not_name_a_stack_made_in_its_slot() {
    let (t, mut s) = dealt_large();
    let card = LargeCardIx::FIRST;
    let blocker = make_battlefield_stack(&t, &mut s, Seat::P1, 1, Copiable::of_card(card));
    let token = make_battlefield_stack(&t, &mut s, Seat::P0, 1, Copiable::of_card(card));
    s.remember(blocker, Memo::WasBlocking(Link::to(s.object_ref(token))))
        .unwrap();
    s.move_object(&mut Sink::off(), token, Zone::Exile, Place::Top)
        .unwrap();
    s.cease_to_exist(token).unwrap();
    let stack = make_battlefield_stack(&t, &mut s, Seat::P0, 2, Copiable::of_card(card));
    assert_eq!(stack, token, "the new stack reuses the freed pool slot");
    s.check_invariants(&t).unwrap();

    s.remember(blocker, Memo::WasBlocking(Link::to(s.object_ref(stack))))
        .unwrap();
    assert!(s.check_invariants(&t).is_err());
}

/// "Whenever one or more creatures attack you, those creatures get -1/-0": a stack of attacking
/// tokens is carried whole, and tokens that leave it for a stack of their own are still among
/// "those creatures".
#[test]
fn tokens_split_from_a_carried_stack_are_carried_too() {
    let (t, mut s) = dealt_large();
    let card = LargeCardIx::FIRST;
    let slot = make_battlefield_stack(&t, &mut s, Seat::P0, 5, Copiable::of_card(card));
    let info = s
        .carry(TriggerInfo::default(), Bitboard::single(slot))
        .unwrap();
    s.put_on_stack(
        &mut Sink::off(),
        StackEntry::<Large>::new(StackItem::Triggered {
            of: AbilityRef::default(),
            info,
        }),
    )
    .unwrap();
    let split = s.split_token_stack(&mut Sink::off(), slot, 2).unwrap();
    let mut both = Bitboard::single(slot);
    both.insert(split);
    assert_eq!(s.carried_group(info), both);
    s.check_invariants(&t).unwrap();
}

/// Splitting a stack and merging two mark no layer result stale, so the base powers kept beside
/// the results move with the permanents.
#[test]
fn base_powers_follow_a_stack_that_splits_and_merges() {
    static READER: CardDef = CardDef {
        name: "Test Reader",
        shape: Shape::Single,
        faces: &[Face {
            types: Types::SORCERY,
            abilities: &[Ability::spell().effect(&Effect::Untap(permanents(
                vellum_card::filter::stat::power_above_base(),
            )))],
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };
    static CARDS: CardTable = CardTable::new(&[&BEAR, &READER]);
    let deck: &[(u8, &str)] = &[(59, "Test Bear"), (1, "Test Reader")];
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [deck, deck]).unwrap();
    let mut s = State::<Small>::new(&t, 11, Profile::EXACT).unwrap().widen();
    let what = Copiable::of_card(LargeCardIx::FIRST);
    let stack = make_battlefield_stack(&t, &mut s, Seat::P0, 3, what);
    let other = make_battlefield_stack(&t, &mut s, Seat::P1, 1, what);
    s.base_pt = vec![(1, 2), (5, 6)];

    let split = s
        .split_token_stack(&mut Sink::recording(), stack, 1)
        .unwrap();
    assert_eq!(s.base_power(&t, split), 1);
    assert_eq!(s.base_toughness(&t, split), 2);
    assert_eq!(s.base_power(&t, other), 5);
    assert_eq!(s.base_toughness(&t, other), 6);

    let last = make_battlefield_stack(&t, &mut s, Seat::P1, 2, what);
    s.base_pt.push((7, 8));
    s.derived[3].power = 9;
    s.coalesce_token_stacks(|_, _| true);
    assert_eq!(s.battlefield().len(), 3);
    assert_eq!(s.base_power(&t, stack), 1);
    assert_eq!(s.base_toughness(&t, stack), 2);
    assert_eq!(s.base_power(&t, other), 5);
    assert_eq!(s.base_toughness(&t, other), 6);
    assert_eq!(s.base_power(&t, last), 7);
    assert_eq!(s.base_toughness(&t, last), 8);
}

/// Two creatures of one power whose base powers differ are not alike once they have left (see CR
/// 608.2h), so the triggers that name them are not put on the stack as one.
#[test]
fn departed_creatures_of_different_base_powers_are_not_alike() {
    static CARDS: CardTable = CardTable::new(&[&BEAR]);
    let deck: &[(u8, &str)] = &[(60, "Test Bear")];
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [deck, deck]).unwrap();
    let mut s = State::<Small>::new(&t, 11, Profile::EXACT).unwrap().widen();
    let what = Copiable::of_card(LargeCardIx::FIRST);
    let slots = [Seat::P0, Seat::P0, Seat::P0]
        .map(|seat| make_battlefield_stack(&t, &mut s, seat, 1, what));
    let power = s.derived[0].power;
    s.base_pt = vec![(power, 2), (power, 2), (power + 1, 2)];
    for slot in slots {
        s.record_last_known(&t, s.permanent_at(slot).unwrap())
            .unwrap();
    }
    let [first, same, other] = slots.map(|slot| s.last_known(s.object_ref(slot)).unwrap());
    assert!(first.alike(same));
    assert!(!first.alike(other));
}

/// A stack of three identical tokens triggers together on a creature dying, and the exploit
/// ability of one of them sacrificed it (see CR 702.110b): one trigger is set apart as that
/// token's, and the triggers of another source or on another creature are not noted.
#[test]
fn one_token_of_a_stack_exploits_a_creature() {
    let (t, mut s) = dealt_large();
    let what = Copiable::of_card(LargeCardIx::FIRST);
    let tokens = make_battlefield_stack(&t, &mut s, Seat::P0, 3, what);
    let other = make_battlefield_stack(&t, &mut s, Seat::P0, 1, what);
    let (source, dead) = (s.object_ref(tokens), s.object_ref(other));
    let waiting = |source, object, count| PendingTrigger::<Large> {
        of: AbilityRef {
            source: Some(source),
            ..AbilityRef::default()
        },
        info: TriggerInfo::new(Some(object), Seat::P1, 0),
        words: None,
        batch: Batch::of(count, true).unwrap(),
    };
    for trigger in [
        waiting(source, dead, 3),
        waiting(source, source, 3),
        waiting(dead, dead, 1),
    ] {
        s.queue_trigger(trigger).unwrap();
    }
    s.note_exploited(source, dead).unwrap();
    let found: Vec<_> = (s.triggers().iter())
        .map(|tr| (tr.info.by_own_exploit(), tr.batch.count(), tr.info.player()))
        .collect();
    assert_eq!(
        found,
        [
            (false, 2, Seat::P1),
            (false, 3, Seat::P1),
            (false, 1, Seat::P1),
            (true, 1, Seat::P1)
        ]
    );
}

/// "Choose a creature at random": each token of a stack is a creature, so a creature beside a
/// million tokens in one slot is all but never the one chosen.
#[test]
fn a_random_pick_counts_each_token_of_a_stack() {
    let (t, mut s) = dealt_large();
    let what = Copiable::of_card(LargeCardIx::FIRST);
    let alone = make_battlefield_stack(&t, &mut s, Seat::P0, 1, what);
    let stack = make_battlefield_stack(&t, &mut s, Seat::P1, 1_000_000, what);
    let both: Bitboard<LargeSlot> = [alone, stack].into_iter().collect();
    for _ in 0..50 {
        let picked = crate::chance::pick_at_random(&mut s, &t, &mut Sink::off(), both);
        assert_eq!(picked.unwrap(), stack);
    }
}
