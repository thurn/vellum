//! "Has all names of nonlegendary creature cards in addition to its name" (see [CR 201.2a]): what a
//! name of the card table is compared with, and what it is not.
//!
//! [CR 201.2a]: https://yawgatog.com/resources/magic-rules/#R2012a

use vellum_card::definition::card;
use vellum_card::prelude::*;
use vellum_kernel::filter::same_name;

use super::LAND;
use super::cast::{BEAR, Game};
use crate::facade::card::Purpose;
use crate::facade::ids::Slot;
use crate::facade::{CardTable, Decklist, Profile};

const NONLEGENDARY_CREATURES: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
]);
const CREATURE: Face = Face::EMPTY.types(Types::CREATURE).power_toughness(1, 1);

static KIT: CardDef = card(
    "Test Kit",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .subtypes(Subtypes::of(&[Subtype::Equipment]))
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AllNames(&NONLEGENDARY_CREATURES)],
        })])],
);
static BADGE: CardDef = card(
    "Test Badge",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .subtypes(Subtypes::of(&[Subtype::Equipment]))
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::SetName("Test Nobody")],
        })])],
);
static LEGEND: CardDef = card("Test Legend", &[CREATURE.supertypes(Supertypes::LEGENDARY)]);
static OTHER_LEGEND: CardDef = card(
    "Test Other Legend",
    &[CREATURE.supertypes(Supertypes::LEGENDARY)],
);
/// In no deck, so no card of the game has its name.
static ABSENT: CardDef = card("Test Absent", &[CREATURE]);

static CARDS: CardTable =
    CardTable::new(&[&LAND, &BEAR, &KIT, &BADGE, &LEGEND, &OTHER_LEGEND, &ABSENT]);
const DECK: &Decklist = &[
    (20, "Test Land"),
    (4, "Test Bear"),
    (4, "Test Kit"),
    (4, "Test Badge"),
    (4, "Test Legend"),
    (4, "Test Other Legend"),
];

/// A game, and a legend of this player's with one of these Equipment on it for each name, the
/// first with the earliest timestamp.
fn equipped(with: &[&str]) -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let legend = g.give(me, "Test Legend", Zone::Battlefield);
    for name in with {
        let equipment = g.give(me, name, Zone::Battlefield);
        g.s.board().attach(equipment, legend);
    }
    (g, legend)
}

#[test]
fn it_has_the_names_of_nonlegendary_creature_cards_and_its_own() {
    let (g, legend) = equipped(&["Test Kit"]);
    let has = |name| g.s.has_name(&g.t, legend, name);
    for name in ["Test Legend", "Test Bear", "Test Absent"] {
        assert!(has(name), "{name}");
    }
    // Not a legendary card's, a noncreature card's, or one that no card has, as a token's.
    for name in ["Test Other Legend", "Test Land", "Test Kit", "Zombie", ""] {
        assert!(!has(name), "{name}");
    }
    assert!(g.s.is_named(&g.t, legend, "Test Absent"));
}

#[test]
fn it_shares_a_name_with_such_a_card_and_with_another_like_it() {
    let (mut g, legend) = equipped(&["Test Kit"]);
    let me = g.me;
    let bear = g.give(me, "Test Bear", Zone::Battlefield);
    let land = g.give(me, "Test Land", Zone::Battlefield);
    let other = g.give(me, "Test Other Legend", Zone::Battlefield);
    let share = |g: &Game, slot| {
        let (one, two) = (g.s.names_of(&g.t, legend), g.s.names_of(&g.t, slot));
        assert_eq!(same_name(one, two), same_name(two, one));
        same_name(one, two)
    };
    assert!(share(&g, bear) && !share(&g, land) && !share(&g, other));
    let second = g.give(me, "Test Kit", Zone::Battlefield);
    g.s.board().attach(second, other);
    assert!(share(&g, other));
}

/// Two different legends that each have all those names have one in common, so the legend rule takes
/// one of them (see CR 704.5j). With one Equipment they share none.
#[test]
fn the_legend_rule_compares_every_name() {
    for kits in 1..=2 {
        let (mut g, _) = equipped(&["Test Kit"]);
        let me = g.me;
        let other = g.give(me, "Test Other Legend", Zone::Battlefield);
        if kits == 2 {
            let second = g.give(me, "Test Kit", Zone::Battlefield);
            g.s.board().attach(second, other);
        }
        g.main(me);
        let asked = g.decide().prompt.purpose == Purpose::LegendRule;
        assert_eq!(asked, kits == 2);
    }
}

/// How many different names the creatures have: one that has all names adds none beside another
/// whose name it has, and one beside a legend whose name it lacks.
#[test]
fn it_adds_no_different_name_beside_one_that_it_has() {
    let (mut g, legend) = equipped(&["Test Kit"]);
    let me = g.me;
    let bear = g.give(me, "Test Bear", Zone::Battlefield);
    let other = g.give(me, "Test Other Legend", Zone::Battlefield);
    assert_eq!(g.s.names_among(&g.t, [legend]), 1);
    assert_eq!(g.s.names_among(&g.t, [legend, bear]), 1);
    assert_eq!(g.s.names_among(&g.t, [legend, other]), 2);
}

/// A name set later is the only one (see CR 612.8), and one set earlier is its own name.
#[test]
fn a_name_set_later_takes_the_others_away() {
    let (g, legend) = equipped(&["Test Kit", "Test Badge"]);
    assert!(g.s.has_name(&g.t, legend, "Test Nobody"));
    assert!(!g.s.has_name(&g.t, legend, "Test Bear"));
    let (g, legend) = equipped(&["Test Badge", "Test Kit"]);
    assert!(g.s.has_name(&g.t, legend, "Test Nobody"));
    assert!(g.s.has_name(&g.t, legend, "Test Bear"));
    assert!(!g.s.has_name(&g.t, legend, "Test Legend"));
}
