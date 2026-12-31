//! The three ways to count a set of slots that may hold token stacks: `each_token`,
//! `one_per_stack` and `unstacked`.

use super::*;

/// A game with a stack of three tokens and an ordinary token on the battlefield, and both slots.
fn three_and_one() -> (State<Large>, [LargeSlot; 2]) {
    let (t, mut s) = dealt_large();
    let bear = Copiable::of_card(LargeCardIx::FIRST);
    let slots = [3, 1].map(|count| make_battlefield_stack(&t, &mut s, Seat::P0, count, bear));
    (s, slots)
}

#[test]
fn each_token_counts_every_token_of_a_stack() {
    let (s, [stack, single]) = three_and_one();
    let both = Bitboard::single(stack) | Bitboard::single(single);
    let all = s.each_token(both);
    assert_eq!(all.count(), 4);
    assert_eq!(s.count_objects(both), 4);
    assert!(all.several());
    assert_eq!(all.sole(), None);
    assert_eq!(all.sum(|_| 2), 8);
    assert_eq!(s.sum_objects(both, |_| 2), 8);
    assert_eq!(all.fold(0, |acc, _, tokens| acc + tokens * tokens), 10);
    let sorted = all.sorted(|slot, tokens| (tokens, slot));
    assert_eq!(sorted, [(1, single), (3, stack)]);

    // Only the tokens that `f` holds for are counted.
    assert!(all.at_least(0, |_| false));
    assert!(all.at_least(4, |_| true) && !all.at_least(5, |_| true));
    assert!(all.at_least(3, |slot| slot == stack) && !all.at_least(4, |slot| slot == stack));
    assert!(!all.at_least(2, |slot| slot == single));
}

#[test]
fn a_stack_alone_is_several_tokens_and_never_the_sole_one() {
    let (s, [stack, single]) = three_and_one();
    let one_stack = s.each_token(Bitboard::single(stack));
    assert!(one_stack.several());
    assert_eq!(one_stack.sole(), None);

    // A stack elsewhere changes nothing for slots that hold none.
    let one_token = s.each_token(Bitboard::single(single));
    assert!(!one_token.several());
    assert_eq!(one_token.sole(), Some(single));
    assert_eq!(one_token.fold(0, |acc, _, tokens| acc + tokens), 1);

    let none = s.each_token(Bitboard::EMPTY);
    assert_eq!(
        (none.count(), none.several(), none.sole()),
        (0, false, None)
    );
}

#[test]
fn one_per_stack_counts_each_slot_once() {
    let (s, [stack, single]) = three_and_one();
    let both = (Bitboard::single(stack) | Bitboard::single(single)).one_per_stack();
    assert_eq!(both.count(), 2);
    assert!(both.several() && both.at_least(2, |_| true) && !both.at_least(3, |_| true));
    assert_eq!(both.sum(|slot| s.multiplicity(slot)), 4);
    assert_eq!(both.fold(0, |acc, _| acc + 1), 2);
    let mut slots = [stack, single];
    slots.sort_unstable();
    assert_eq!(both.sorted(|slot| slot), slots);
    let one = Bitboard::single(stack).one_per_stack();
    assert!(!one.several());
    assert_eq!(one.sole(), Some(stack));
}

#[test]
fn counts_and_sums_of_tokens_do_not_overflow() {
    let (t, mut s) = dealt_large();
    let bear = Copiable::of_card(LargeCardIx::FIRST);
    let both = [MAX_MULTIPLICITY; 2]
        .map(|count| make_battlefield_stack(&t, &mut s, Seat::P0, count, bear))
        .into_iter()
        .collect();
    assert_eq!(s.each_token(both).count(), MAX_MULTIPLICITY);
    assert_eq!(s.each_token(both).sum(|_| 3), u64::MAX);
}

#[test]
fn unstacked_counts_the_cards_of_a_library() {
    let (s, _) = three_and_one();
    let library = s.zone(ZoneKey::Of(Seat::P0, Zone::Library));
    assert!(library.count() > 1);
    assert_eq!(s.unstacked(library).count(), library.count());
}

#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "a stack of tokens among cards")]
fn unstacked_refuses_a_stack_in_a_debug_build() {
    let (s, [stack, _]) = three_and_one();
    let _ = s.unstacked(Bitboard::single(stack));
}
