//! The brute force of mana ability sequences on small boards with known answers.
//!
//! Implements: none. Tests of the reference.

use super::{Activation, activation, sequences_pay};
use crate::card::{Ability, Cost, CostPart, ManaColor, ManaCost, ManaSet, mana};
use vellum_card::Term;

const W: u8 = 1;
const U: u8 = 2;

/// "{1}, {T}: Add {C}{C}.", whose product is two terms.
static STONE: Ability = Ability::mana_of(
    Cost::of(mana("{1}"), &[CostPart::TAP]),
    &[
        Term::one(ManaColor::Colorless),
        Term::one(ManaColor::Colorless),
    ],
);
static PLAINS: Ability = Ability::tap_for_mana(ManaSet::one(ManaColor::White));

/// "{1}, {T}: Add {C}{C}.", as two terms of one mana.
fn mind_stone_like() -> Vec<Activation> {
    vec![activation(&STONE).expect("read")]
}

fn plains() -> Vec<Activation> {
    vec![activation(&PLAINS).expect("read")]
}

/// A source that costs {1} to make two mana cannot pay for itself: its own mana is made
/// after its price is paid.
#[test]
fn a_priced_source_cannot_pay_its_own_price() {
    let alone = [mind_stone_like()];
    assert_eq!(
        sequences_pay(&[], &alone, ManaCost::generic(1)),
        Some(false)
    );
    assert_eq!(
        sequences_pay(&[], &alone, ManaCost::generic(2)),
        Some(false)
    );
    // One floating mana pays its price: two mana, never three.
    assert_eq!(
        sequences_pay(&[U], &alone, ManaCost::generic(2)),
        Some(true)
    );
    assert_eq!(
        sequences_pay(&[U], &alone, ManaCost::generic(3)),
        Some(false)
    );
}

/// Two of them and one land make three: the land pays the first price, and one of its two
/// mana pays the second's.
#[test]
fn two_priced_sources_and_a_land_make_three() {
    let board = [mind_stone_like(), mind_stone_like(), plains()];
    assert_eq!(sequences_pay(&[], &board, ManaCost::generic(3)), Some(true));
    assert_eq!(
        sequences_pay(&[], &board, ManaCost::generic(4)),
        Some(false)
    );
    // The Plains' {W} pays a price or the cost, never both: no {W} is left once the
    // stones are tapped, and without them it is the only mana.
    assert_eq!(sequences_pay(&[], &board, mana("{W}")), Some(true));
    assert_eq!(sequences_pay(&[], &board, mana("{1}{W}")), Some(false));
    assert_eq!(sequences_pay(&[], &board, mana("{C}{C}{C}")), Some(true));
}

/// Units of a term chosen apart may each be any of its kinds; a term of one kind for all
/// its units makes all of them that kind.
#[test]
fn a_term_chooses_its_kinds_as_it_says() {
    let apart = [vec![Activation::of(ManaCost::NONE, &[(W | U, 2, false)])]];
    assert_eq!(sequences_pay(&[], &apart, mana("{W}{U}")), Some(true));
    let together = [vec![Activation::of(ManaCost::NONE, &[(W | U, 2, true)])]];
    assert_eq!(sequences_pay(&[], &together, mana("{W}{U}")), Some(false));
    assert_eq!(sequences_pay(&[], &together, mana("{U}{U}")), Some(true));
}

/// Each source can tap for one mana of any color or tap and sacrifice itself for {G}{G}.
/// Listing the five colors separately would exhaust the reference's starting pools.
#[test]
fn one_mana_of_any_color_remains_one_choice_beside_a_sacrifice() {
    let tap = Activation::of(ManaCost::NONE, &[(ManaSet::any_color(1).colors, 1, true)]);
    let sacrifice = Activation::of(ManaCost::NONE, &[(1 << ManaColor::Green.index(), 2, false)]);
    let board = vec![vec![tap, sacrifice]; 6];
    assert_eq!(
        sequences_pay(&[], &board, mana("{W}{U}{B}{R}{G}{G}{G}")),
        Some(true)
    );
    assert_eq!(
        sequences_pay(&[], &board, mana("{W}{W}{W}{W}{W}{W}{G}")),
        Some(false)
    );
}
