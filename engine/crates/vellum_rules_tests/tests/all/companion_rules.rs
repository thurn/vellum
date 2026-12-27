//! Companion conditions on a starting deck as a whole, and odd and even mana values ([CR 702.139a]):
//! "Before the game begins, you may reveal one card you own from outside the game with a companion
//! ability whose condition is fulfilled by your starting deck."
//!
//! [CR 702.139a]: https://yawgatog.com/resources/magic-rules/#R702139a

use crate::COMMANDER_FORMAT;
use crate::facade::card::{Ability, CardDef, Face, Types, mana};
use crate::facade::ids::Seat;
use crate::facade::{CardTable, Decklist, GameTable, Profile, State};
use vellum_card::definition::{Shape, card, card_with_shape};
use vellum_card::prelude::{mana_value_even, mana_value_odd};
use vellum_card::{DeckCondition, DeckRule, Filter};
use vellum_kernel::format::Format;

const NONLAND: Filter = Filter::Not(&Filter::Types(Types::LAND));

const fn companion(ability: &'static [Ability]) -> Face {
    Face {
        cost: mana("{1}{W}{W}"),
        types: Types::CREATURE,
        power: Some(3),
        toughness: Some(2),
        abilities: ability,
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

static BIG: CardDef = card(
    "Test Big",
    &[companion(&[Ability::companion_rule(
        &DeckRule::ExtraCards(20),
    )])],
);
static SINGLE: CardDef = card(
    "Test Single",
    &[companion(&[Ability::companion_rule(
        &DeckRule::UniqueNames(NONLAND),
    )])],
);
static SHARED: CardDef = card(
    "Test Shared",
    &[companion(&[Ability::companion_rule(
        &DeckRule::SharedCardType(NONLAND),
    )])],
);
static SYMBOLS: CardDef = card(
    "Test Symbols",
    &[companion(&[Ability::companion_rule(
        &DeckRule::NoDuplicateManaSymbols,
    )])],
);
static ODD: CardDef = card(
    "Test Odd",
    &[companion(&[Ability::companion(&DeckCondition {
        each: NONLAND,
        has: mana_value_odd(),
    })])],
);
static EVEN: CardDef = card(
    "Test Even",
    &[companion(&[Ability::companion(&DeckCondition {
        each: Filter::Any,
        has: mana_value_even(),
    })])],
);

macro_rules! cards {
    ($($name:ident $title:literal $cost:literal $types:expr),* $(,)?) => {
        $(static $name: CardDef = card($title, &[Face {
            cost: mana($cost),
            types: $types,
            has_mana_cost: true,
            ..Face::EMPTY
        }]);)*
    };
}

const ARTIFACT_CREATURE: Types = Types::ARTIFACT.union(Types::CREATURE);

cards! {
    LAND "Land" "" Types::LAND,
    ZERO "Zero" "{0}" Types::ARTIFACT,
    ONE "One" "{W}" Types::INSTANT,
    TWO "Two" "{1}{W}" Types::ARTIFACT,
    THREE "Three" "{2}{W}" ARTIFACT_CREATURE,
    TWICE "Twice" "{W}{W}" Types::CREATURE,
    XX "Double X" "{X}{X}{W}" ARTIFACT_CREATURE,
    X "Single X" "{X}{W}" Types::CREATURE,
}

/// A split card: an instant for {W} and a sorcery for {2}{W}, so {2}{W}{W} together.
static SPLIT: CardDef = card_with_shape(
    "Split",
    Shape::Split { fuse: false },
    &[
        Face {
            cost: mana("{W}"),
            types: Types::INSTANT,
            has_mana_cost: true,
            ..Face::EMPTY
        },
        Face {
            cost: mana("{2}{W}"),
            types: Types::SORCERY,
            has_mana_cost: true,
            ..Face::EMPTY
        },
    ],
);

static CARDS: CardTable = CardTable::new(&[
    &BIG, &SINGLE, &SHARED, &SYMBOLS, &ODD, &EVEN, &LAND, &ZERO, &ONE, &TWO, &THREE, &TWICE, &XX,
    &X, &SPLIT,
]);

/// Whether `deck` may reveal `companion`, beside a second card in the sideboard that no condition
/// accepts.
fn reveals(companion: &CardDef, deck: &Decklist) -> bool {
    let sideboard: &Decklist = &[(1, companion.name), (1, XX.name)];
    let lands: &Decklist = &[(60, LAND.name)];
    let t =
        GameTable::with_sideboards(Format::CONSTRUCTED, &CARDS, [deck, lands], [sideboard, &[]])
            .unwrap();
    let s: State = State::new(&t, 7, Profile::EXACT).unwrap();
    s.companion_choices(&t, Seat::P0).count() == 1
}

#[test]
fn a_deck_of_twenty_cards_more_than_the_minimum() {
    for (lands, twos, expected) in [
        (40, 20, false),
        (59, 20, false),
        (60, 20, true),
        (61, 20, true),
    ] {
        let deck: &Decklist = &[(lands, LAND.name), (twos, TWO.name)];
        assert_eq!(reveals(&BIG, deck), expected, "{lands} and {twos}");
    }
    assert_eq!(
        COMMANDER_FORMAT.minimum_deck(),
        None,
        "an exact size has no larger deck"
    );
}

#[test]
fn each_nonland_card_has_a_different_name() {
    assert!(reveals(
        &SINGLE,
        &[(58, LAND.name), (1, ONE.name), (1, TWO.name)]
    ));
    assert!(!reveals(&SINGLE, &[(58, LAND.name), (2, ONE.name)]));
}

#[test]
fn each_nonland_card_shares_one_card_type() {
    let shared = |cards: &[&CardDef]| {
        let mut deck = vec![(50, LAND.name)];
        deck.extend(cards.iter().map(|card| (2, card.name)));
        reveals(&SHARED, &deck)
    };
    assert!(shared(&[]));
    assert!(shared(&[&ZERO, &TWO, &THREE]), "artifacts");
    assert!(shared(&[&THREE, &TWICE]), "creatures");
    assert!(
        !shared(&[&TWO, &THREE, &TWICE]),
        "each pair of neighbors shares a type, and no type is all three's"
    );
    assert!(
        shared(&[&ONE, &SPLIT]),
        "a split card has the types of both halves"
    );
}

#[test]
fn no_card_repeats_a_mana_symbol() {
    let single = |card: &CardDef| reveals(&SYMBOLS, &[(59, LAND.name), (1, card.name)]);
    for card in [&LAND, &ZERO, &ONE, &TWO, &THREE, &X] {
        assert!(single(card), "{}", card.name);
    }
    for card in [&TWICE, &XX, &SPLIT] {
        assert!(!single(card), "{}", card.name);
    }
}

/// X is 0 in a deck, 0 is even, and a split card has the mana value of both halves.
#[test]
fn mana_values_are_odd_or_even() {
    let single = |by: &CardDef, card: &CardDef| reveals(by, &[(59, LAND.name), (1, card.name)]);
    for (card, odd) in [
        (&LAND, None),
        (&ZERO, Some(false)),
        (&ONE, Some(true)),
        (&TWO, Some(false)),
        (&THREE, Some(true)),
        (&X, Some(true)),
        (&SPLIT, Some(false)),
    ] {
        // The odd condition leaves lands out, whose mana value of 0 is even.
        assert_eq!(single(&ODD, card), odd != Some(false), "odd: {}", card.name);
        assert_eq!(
            single(&EVEN, card),
            odd != Some(true),
            "even: {}",
            card.name
        );
    }
}
