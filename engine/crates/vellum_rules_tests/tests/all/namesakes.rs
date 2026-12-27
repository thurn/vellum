//! "Each nontoken creature you control gets +1/+1 for each other creature you control with the same
//! name as that creature.": an amount counted apart for each creature the ability affects
//! ([CR 201.2a]): "An object with no name doesn't have the same name as any other object, including
//! another object with no name."
//!
//! [CR 201.2a]: https://yawgatog.com/resources/magic-rules/#R2012a

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{BEAR, Game};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::{CardTable, Decklist, Profile};

const YOUR_CREATURES: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
]));

static NAMESAKES: Amount = Amount::Count(&Objects::Other(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::SameNameAs(&Objects::Those),
]))));

static MIRROR: CardDef = card(
    "Test Mirror",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: YOUR_CREATURES,
            condition: None,
            modifications: &[Modification::plus_pt_by(&NAMESAKES, &NAMESAKES)],
        })])],
);

/// "The number of other creatures you control", said of each creature that gets the bonus.
static OTHERS: Amount = Amount::Count(&Objects::ExceptThose(&YOUR_CREATURES));

static BANNER: CardDef = card(
    "Test Banner",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: YOUR_CREATURES,
            condition: None,
            modifications: &[Modification::plus_pt_by(&OTHERS, &OTHERS)],
        })])],
);

/// "For each +1/+1 counter on other creatures you control", said of each creature that gets the
/// bonus.
static COUNTERS_ON_OTHERS: Amount =
    Amount::Counters(Objects::ExceptThose(&YOUR_CREATURES), CounterKind::PlusOne);

static SHRINE: CardDef = card(
    "Test Shrine",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: YOUR_CREATURES,
            condition: None,
            modifications: &[Modification::plus_pt_by(
                &COUNTERS_ON_OTHERS,
                &COUNTERS_ON_OTHERS,
            )],
        })])],
);

static OX: CardDef = card(
    "Test Ox",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(3, 3)],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &OX, &MIRROR, &BANNER, &SHRINE]);

const DECK: &Decklist = &[
    (20, "Test Land"),
    (8, "Test Bear"),
    (4, "Test Ox"),
    (2, "Test Mirror"),
    (1, "Test Banner"),
    (1, "Test Shrine"),
];

/// What the mirrors add to the power of the creature in `slot`, printed with power `printed`.
fn bonus(g: &mut Game, slot: Slot, printed: i32) -> i32 {
    vellum_rules::continuous::layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();
    let derived = g.s.derived(slot);
    assert_eq!(derived.power, derived.toughness);
    i32::from(derived.power) - printed
}

#[test]
fn each_creature_counts_the_others_with_its_own_name() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let bears = [(); 3].map(|()| g.give(me, "Test Bear", Zone::Battlefield));
    let ox = g.give(me, "Test Ox", Zone::Battlefield);
    // An opponent's creature counts for nobody else and gets nothing.
    let theirs = g.give(them, "Test Bear", Zone::Battlefield);
    g.give(me, "Test Mirror", Zone::Battlefield);
    for bear in bears {
        assert_eq!(bonus(&mut g, bear, 2), 2);
    }
    assert_eq!(bonus(&mut g, ox, 3), 0);
    assert_eq!(bonus(&mut g, theirs, 2), 0);

    // Each of two such permanents counts once.
    let second = g.give(me, "Test Ox", Zone::Battlefield);
    g.give(me, "Test Mirror", Zone::Battlefield);
    assert_eq!(bonus(&mut g, bears[0], 2), 4);
    assert_eq!(bonus(&mut g, ox, 3), 2);
    assert_eq!(bonus(&mut g, second, 3), 2);
}

#[test]
fn a_creature_that_leaves_is_counted_no_more() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let first = g.give(me, "Test Bear", Zone::Battlefield);
    g.give(me, "Test Bear", Zone::Battlefield);
    g.give(me, "Test Mirror", Zone::Battlefield);
    assert_eq!(bonus(&mut g, first, 2), 1);
    let gone = g.give(me, "Test Bear", Zone::Battlefield);
    assert_eq!(bonus(&mut g, first, 2), 2);
    g.s.move_object(
        &mut Sink::off(),
        gone,
        Zone::Graveyard,
        crate::facade::zone::Place::Top,
    )
    .unwrap();
    assert_eq!(bonus(&mut g, first, 2), 1);
}

/// The creature that gets the bonus is left out, and not the permanent with the ability.
#[test]
fn each_creature_counts_the_other_creatures() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let bear = g.give(me, "Test Bear", Zone::Battlefield);
    let theirs = g.give(them, "Test Bear", Zone::Battlefield);
    g.give(me, "Test Banner", Zone::Battlefield);
    assert_eq!(bonus(&mut g, bear, 2), 0);
    let ox = g.give(me, "Test Ox", Zone::Battlefield);
    assert_eq!(bonus(&mut g, bear, 2), 1);
    assert_eq!(bonus(&mut g, ox, 3), 1);
    assert_eq!(bonus(&mut g, theirs, 2), 0);
}

/// Each creature that gets the bonus leaves out its own counters and no others, and a counter
/// put on another creature later counts at once.
#[test]
fn each_creature_counts_the_counters_on_the_others() {
    fn put(g: &mut Game, slot: Slot, count: u8) {
        let object = g.s.current(g.s.object_ref(slot)).unwrap();
        let _added = (g.s.add_counters(object, CounterKind::PlusOne, count, false)).unwrap();
    }
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let bear = g.give(me, "Test Bear", Zone::Battlefield);
    let ox = g.give(me, "Test Ox", Zone::Battlefield);
    let theirs = g.give(them, "Test Bear", Zone::Battlefield);
    g.give(me, "Test Shrine", Zone::Battlefield);
    put(&mut g, theirs, 4);
    put(&mut g, bear, 1);
    // The counter itself, and none from the ox.
    assert_eq!(bonus(&mut g, bear, 2), 1);
    assert_eq!(bonus(&mut g, ox, 3), 1);
    assert_eq!(bonus(&mut g, theirs, 2), 4);
    put(&mut g, bear, 1);
    put(&mut g, ox, 1);
    assert_eq!(bonus(&mut g, bear, 2), 3);
    assert_eq!(bonus(&mut g, ox, 3), 3);
}
