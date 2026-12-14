//! "The greatest power among creatures you control" (`Amount::Greatest`) and "the number of
//! different [quality] among [objects]" (`Amount::Distinct`), with test-only cards: free
//! sorceries that gain life equal to the amount.

use vellum_card::prelude::{
    Ability, Amount, CardDef, Effect, Face, Filter, ManaCost, Objects, Players, Quality, Stat,
    Subtype, Subtypes, Types, Zone as CardZone, card,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Profile};

const CREATURES_YOU_CONTROL: Objects = Objects::All {
    zone: CardZone::Battlefield,
    filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
};
const LANDS_YOU_CONTROL: Objects = Objects::All {
    zone: CardZone::Battlefield,
    filter: Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
};

/// A free sorcery: "You gain life equal to the greatest power among creatures you control."
static GREATEST: CardDef = card(
    "Test Greatest Power",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&Effect::GainLife {
            player: Players::You,
            amount: Amount::Greatest(Stat::Power, &CREATURES_YOU_CONTROL),
        })])],
);
/// "You gain life equal to five plus the greatest power among creatures you control", which
/// uses a negative greatest power as it is (CR 107.1b).
static FIVE_PLUS_GREATEST: CardDef = card(
    "Test Five Plus Greatest",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&Effect::GainLife {
            player: Players::You,
            amount: Amount::Plus(5, &Amount::Greatest(Stat::Power, &CREATURES_YOU_CONTROL)),
        })])],
);
/// "You gain life equal to the number of basic land types among lands you control."
static DOMAIN: CardDef = card(
    "Test Domain",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&Effect::GainLife {
            player: Players::You,
            amount: Amount::Distinct(Quality::BasicLandType, &LANDS_YOU_CONTROL),
        })])],
);
/// "You gain life equal to the number of different names among lands you control."
static NAMES: CardDef = card(
    "Test Land Names",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&Effect::GainLife {
            player: Players::You,
            amount: Amount::Distinct(Quality::Name, &LANDS_YOU_CONTROL),
        })])],
);

static THREE_ONE: CardDef = card(
    "Test Three One",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .subtypes(Subtypes::of(&[]))
        .power_toughness(3, 1)],
);
static MINUS_ONE: CardDef = card(
    "Test Minus One",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .subtypes(Subtypes::of(&[]))
        .power_toughness(-1, 4)],
);
static MINUS_TWO: CardDef = card(
    "Test Minus Two",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .subtypes(Subtypes::of(&[]))
        .power_toughness(-2, 4)],
);
static PLAINS: CardDef = card(
    "Test Plains",
    &[Face::EMPTY
        .types(Types::LAND)
        .subtypes(Subtypes::of(&[Subtype::Plains]))],
);
static ISLAND_SWAMP: CardDef = card(
    "Test Island Swamp",
    &[Face::EMPTY
        .types(Types::LAND)
        .subtypes(Subtypes::of(&[Subtype::Island, Subtype::Swamp]))],
);
/// A Forest creature land, as Dryad Arbor is.
static ARBOR: CardDef = card(
    "Test Arbor",
    &[Face::EMPTY
        .types(Types::LAND.union(Types::CREATURE))
        .subtypes(Subtypes::of(&[Subtype::Forest]))
        .power_toughness(1, 1)],
);
static FOREST: CardDef = card(
    "Test Forest",
    &[Face::EMPTY
        .types(Types::LAND)
        .subtypes(Subtypes::of(&[Subtype::Forest]))],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &GREATEST,
    &FIVE_PLUS_GREATEST,
    &DOMAIN,
    &NAMES,
    &THREE_ONE,
    &MINUS_ONE,
    &MINUS_TWO,
    &PLAINS,
    &ISLAND_SWAMP,
    &ARBOR,
    &FOREST,
]);

const DECK: &Decklist = &[
    (20, "Test Land"),
    (2, "Test Greatest Power"),
    (2, "Test Five Plus Greatest"),
    (2, "Test Domain"),
    (2, "Test Land Names"),
    (2, "Test Three One"),
    (2, "Test Minus One"),
    (2, "Test Minus Two"),
    (2, "Test Plains"),
    (2, "Test Island Swamp"),
    (2, "Test Arbor"),
    (2, "Test Forest"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Casts the free sorcery `name` and returns the life its controller gained.
fn gained(g: &mut Game, name: &str) -> i64 {
    let me = g.me;
    let spell = g.give(me, name, Zone::Hand);
    let before = i64::from(g.s.player(me).life());
    g.pick(cast(spell));
    g.pass_both();
    i64::from(g.s.player(me).life()) - before
}

/// `g` with `names` on its player's battlefield.
fn with(names: &[&str]) -> Game {
    let mut g = game();
    let me = g.me;
    for name in names {
        g.give(me, name, Zone::Battlefield);
    }
    g
}

#[test]
fn no_creatures_have_no_greatest_power() {
    assert_eq!(gained(&mut with(&[]), "Test Greatest Power"), 0);
}

#[test]
fn the_greatest_power_is_the_largest_not_the_total() {
    let mut g = with(&["Test Three One", "Test Three One", "Test Minus One"]);
    assert_eq!(gained(&mut g, "Test Greatest Power"), 3);
}

#[test]
fn a_negative_greatest_power_sizes_an_effect_as_zero_but_counts_in_a_sum() {
    let mut g = with(&["Test Minus One", "Test Minus Two"]);
    assert_eq!(gained(&mut g, "Test Greatest Power"), 0);
    let mut g = with(&["Test Minus One", "Test Minus Two"]);
    assert_eq!(gained(&mut g, "Test Five Plus Greatest"), 4);
}

#[test]
fn a_land_with_two_basic_land_types_counts_two() {
    let mut g = with(&["Test Island Swamp"]);
    assert_eq!(gained(&mut g, "Test Domain"), 2);
}

#[test]
fn two_plains_count_one_basic_land_type() {
    let mut g = with(&["Test Plains", "Test Plains", "Test Land"]);
    assert_eq!(gained(&mut g, "Test Domain"), 1);
}

#[test]
fn a_forest_creature_land_and_a_forest_count_one_type() {
    let mut g = with(&["Test Arbor", "Test Forest"]);
    assert_eq!(gained(&mut g, "Test Domain"), 1);
}

#[test]
fn lands_count_each_name_once() {
    let mut g = with(&["Test Plains", "Test Plains", "Test Forest", "Test Land"]);
    assert_eq!(gained(&mut g, "Test Land Names"), 3);
}
