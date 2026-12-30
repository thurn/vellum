//! Counters of many kinds that a permanent enters with, with test-only cards: one of each kind on
//! another permanent ([`Replacement::others_enter_with_each_counter_kind_on`]) and one for each keyword
//! of the cards discarded as it enters
//! ([`Replacement::discard_as_enters_for_keyword_counters`]). They cover more kinds than an entering
//! permanent has places for, effects that change how many counters are put, and discarded cards that
//! end up in a library.
//!
//! Implements: none. Exercises CR 122.1, CR 614.12, CR 616.1 and CR 701.9c.

use vellum_card::Replacement;
use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast};
use super::countdowns::settle;
use crate::facade::card::Purpose;
use crate::facade::{CardTable, Decklist, Opt, Profile, Slot};

const CREATURE: Face = Face {
    types: Types::CREATURE,
    power: Some(2),
    toughness: Some(2),
    has_mana_cost: true,
    ..Face::EMPTY
};
static YOUR_CREATURES: Filter = Filter::All(&[Filter::Types(Types::CREATURE), yours()]);

static BEAR: CardDef = card("Test Bear", &[CREATURE]);
/// "For each kind of counter on this creature, each other creature you control enters with a counter
/// of that kind on it."
static GIVER: CardDef = card(
    "Test Giver",
    &[Face {
        abilities: &[
            Ability::replacing(&Replacement::others_enter_with_each_counter_kind_on(
                Objects::This,
                &YOUR_CREATURES,
            )),
            // The layers read keyword counters only in a game with a card that puts them.
            Ability::activated(Cost::NONE).effect(&add_counters(this(), CounterKind::Flying, 1)),
        ],
        ..CREATURE
    }],
);
const KINDS: &[CounterKind] = &[
    CounterKind::Flying,
    CounterKind::FirstStrike,
    CounterKind::DoubleStrike,
    CounterKind::Deathtouch,
    CounterKind::Hexproof,
    CounterKind::Haste,
    CounterKind::Indestructible,
    CounterKind::Lifelink,
    CounterKind::Menace,
    CounterKind::Reach,
    CounterKind::Trample,
    CounterKind::Vigilance,
];
/// "As this creature enters, discard any number of creature cards. It enters with a flying counter on
/// it if a card discarded this way has flying. The same is true for first strike, ..."
static DISCARDER: CardDef = card(
    "Test Discarder",
    &[Face {
        abilities: &[Ability::replacing(
            &Replacement::discard_as_enters_for_keyword_counters(
                &Filter::Types(Types::CREATURE),
                KINDS,
            ),
        )],
        ..CREATURE
    }],
);
static EVERYTHING: CardDef = card(
    "Test Everything",
    &[Face {
        keywords: Keywords::FLYING
            .union(Keywords::FIRST_STRIKE)
            .union(Keywords::DOUBLE_STRIKE)
            .union(Keywords::DEATHTOUCH)
            .union(Keywords::HEXPROOF)
            .union(Keywords::HASTE)
            .union(Keywords::INDESTRUCTIBLE)
            .union(Keywords::LIFELINK)
            .union(Keywords::MENACE)
            .union(Keywords::REACH)
            .union(Keywords::TRAMPLE)
            .union(Keywords::VIGILANCE)
            // Not on the printed list.
            .union(Keywords::SHADOW),
        ..CREATURE
    }],
);
static WARDED: CardDef = card(
    "Test Warded",
    &[Face {
        keywords: Keywords::HEXPROOF_FROM_MONOCOLORED,
        ..CREATURE
    }],
);
/// "If this card would be put into a graveyard from anywhere, reveal it and shuffle it into its
/// owner's library instead."
static RETURNER: CardDef = card(
    "Test Returner",
    &[Face {
        keywords: Keywords::TRAMPLE,
        abilities: &[Ability::replacing(&Replacement::this_shuffled_instead(
            Zone::Graveyard,
        ))],
        ..CREATURE
    }],
);
/// "If one or more counters would be put on a permanent, that many plus one of each of those kinds
/// are put on it instead."
static ONE_MORE: CardDef = card(
    "Test One More",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::replacing(&Replacement::counters_put(
            &Filter::Any,
            None,
            false,
            Rewrite::Plus(1),
        ))],
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &BEAR,
    &GIVER,
    &DISCARDER,
    &EVERYTHING,
    &WARDED,
    &RETURNER,
    &ONE_MORE,
]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (4, BEAR.name),
    (4, GIVER.name),
    (4, DISCARDER.name),
    (4, EVERYTHING.name),
    (4, WARDED.name),
    (4, RETURNER.name),
    (4, ONE_MORE.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Gives `me` a Giver with a counter of each of `kinds`, and `plus_ones` +1/+1 counters.
fn giver(g: &mut Game, kinds: &[CounterKind], plus_ones: u8) {
    let giver = g.give(g.me, GIVER.name, Zone::Battlefield);
    let kinds = kinds.iter().map(|&kind| (kind, 1));
    for (kind, n) in kinds.chain([(CounterKind::PlusOne, plus_ones)]) {
        let object = g.s.current(g.s.object_ref(giver)).unwrap();
        let _ = g.s.add_counters(object, kind, n, true).unwrap();
    }
}

/// Casts the card named `name` from `me`'s hand and passes until it resolves or asks.
fn cast_named(g: &mut Game, name: &str) -> Slot {
    let slot = g.give(g.me, name, Zone::Hand);
    g.pick(cast(slot));
    g.pass_both();
    slot
}

/// Casts the Discarder, which discards `card` alone.
fn discarding(g: &mut Game, card: &str) -> (Slot, Slot) {
    let card = g.give(g.me, card, Zone::Hand);
    let discarder = cast_named(g, DISCARDER.name);
    assert_eq!(g.current().prompt.purpose, Purpose::Discard);
    g.pick(Opt::Object(card));
    // Any other creature card in the opening hand is kept.
    if g.current().prompt.purpose == Purpose::Discard {
        g.pick(Opt::Done);
    }
    settle(g);
    (discarder, card)
}

fn counters(g: &Game, slot: Slot, kind: CounterKind) -> u32 {
    g.s.counters_of(slot, kind).into()
}

#[test]
fn one_counter_of_each_kind_however_many_there_are() {
    for more in [false, true] {
        let mut g = game();
        if more {
            g.give(g.me, ONE_MORE.name, Zone::Battlefield);
        }
        giver(&mut g, KINDS, 3);
        let bear = cast_named(&mut g, BEAR.name);
        settle(&mut g);
        let each = 1 + u32::from(more);
        for &kind in KINDS.iter().chain(&[CounterKind::PlusOne]) {
            assert_eq!(counters(&g, bear, kind), each, "{kind:?}");
        }
        assert!(g.s.derived(bear).keywords.contains(Keywords::VIGILANCE));
    }
}

/// Two permanents each give one of each kind. The counters of a kind are one sum, so an effect that
/// adds one adds it once (see CR 614.5).
#[test]
fn the_counters_of_two_sources_are_one_sum() {
    // All of them on two permanents are more counters than this layout holds.
    let some = &KINDS[..6];
    for more in [false, true] {
        let mut g = game();
        if more {
            g.give(g.me, ONE_MORE.name, Zone::Battlefield);
        }
        giver(&mut g, some, 1);
        giver(&mut g, some, 2);
        let bear = cast_named(&mut g, BEAR.name);
        settle(&mut g);
        for &kind in some.iter().chain(&[CounterKind::PlusOne]) {
            let expected = 2 + u32::from(more);
            assert_eq!(counters(&g, bear, kind), expected, "{kind:?}");
        }
    }
}

/// The counters for the discard join those that another permanent gives.
#[test]
fn a_discard_adds_to_the_counters_of_another_source() {
    let mut g = game();
    g.give(g.me, ONE_MORE.name, Zone::Battlefield);
    giver(&mut g, KINDS, 1);
    let (discarder, card) = discarding(&mut g, EVERYTHING.name);
    assert_eq!(g.s.object(card).zone(), Zone::Graveyard);
    for &kind in KINDS {
        assert_eq!(counters(&g, discarder, kind), 3, "{kind:?}");
    }
    assert_eq!(counters(&g, discarder, CounterKind::PlusOne), 2);
}

#[test]
fn only_the_listed_keywords_give_counters() {
    let mut g = game();
    let (discarder, _) = discarding(&mut g, EVERYTHING.name);
    for &kind in KINDS {
        assert_eq!(counters(&g, discarder, kind), 1, "{kind:?}");
    }
    assert_eq!(counters(&g, discarder, CounterKind::Shadow), 0);
}

/// See CR 702.11d: "A 'hexproof from [quality]' ability is a hexproof ability."
#[test]
fn hexproof_from_a_quality_gives_a_hexproof_counter() {
    let mut g = game();
    let (discarder, _) = discarding(&mut g, WARDED.name);
    assert_eq!(counters(&g, discarder, CounterKind::Hexproof), 1);
}

/// The card was revealed on its way to the library, so its characteristics are defined (see
/// CR 701.9c).
#[test]
fn a_discarded_card_revealed_into_the_library_gives_its_counters() {
    let mut g = game();
    let (discarder, _) = discarding(&mut g, RETURNER.name);
    assert_eq!(counters(&g, discarder, CounterKind::Trample), 1);
    assert_eq!(counters(&g, discarder, CounterKind::Flying), 0);
}
