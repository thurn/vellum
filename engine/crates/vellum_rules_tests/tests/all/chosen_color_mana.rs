//! "Whenever a land's ability causes you to add one or more mana of the chosen color, add an
//! additional one mana of that color" (`ManaChange::AddsChosenColor`), with and without {T}, and
//! "Whenever a basic land is tapped for mana of the chosen color, its controller adds an additional
//! one mana of that color" (`ManaChange::AddsWhenTappedForChosenColor`), of any player's land.

use vellum_card::prelude::{
    Ability, CardDef, ChosenKind, Cost, CostPart, Face, Filter, ManaChange, ManaSet, Replacement,
    Types, card, mana,
};
use vellum_kernel::Number as _;

use super::cast::{Game, cast};
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Opt, Profile};

const GREEN: u8 = 4;

const fn one(color: u8) -> ManaSet {
    ManaSet {
        colors: 1 << color,
        amount: 1,
    }
}

static SUN: CardDef = card(
    "Test Sun",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::ARTIFACT)
        .abilities(&[
            Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
            Ability::mana_change(&ManaChange::AddsChosenColor {
                source: Filter::Types(Types::LAND),
            }),
        ])],
);
static GAUNTLET: CardDef = card(
    "Test Gauntlet",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::ARTIFACT)
        .abilities(&[
            Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
            Ability::mana_change(&ManaChange::AddsWhenTappedForChosenColor {
                tapped: Filter::Types(Types::LAND),
            }),
        ])],
);
static GROVE: CardDef = card(
    "Test Grove",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(one(GREEN))])],
);
static MARSH: CardDef = card(
    "Test Marsh",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(one(1))])],
);
/// A land whose mana ability has no {T}.
static WELL: CardDef = card(
    "Test Well",
    &[Face::EMPTY.types(Types::LAND).abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::SACRIFICE]),
        one(GREEN),
    )])],
);
/// A mana source that is no land.
static ELF: CardDef = card(
    "Test Elf",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::tap_for_mana(one(GREEN))])],
);

static SPROUT: CardDef = card(
    "Test Sprout",
    &[Face::EMPTY
        .cost(mana("{G}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()])],
);
static BUDS: CardDef = card(
    "Test Buds",
    &[Face::EMPTY
        .cost(mana("{G}{G}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()])],
);
static DRIP: CardDef = card(
    "Test Drip",
    &[Face::EMPTY
        .cost(mana("{U}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()])],
);

static CARDS: CardTable = CardTable::new(&[
    &SUN, &GAUNTLET, &GROVE, &MARSH, &WELL, &ELF, &SPROUT, &BUDS, &DRIP,
]);
const DECK: &Decklist = &[
    (4, SUN.name),
    (4, GAUNTLET.name),
    (8, GROVE.name),
    (8, MARSH.name),
    (8, WELL.name),
    (4, ELF.name),
    (4, SPROUT.name),
    (4, BUDS.name),
    (4, DRIP.name),
];

/// A game in which a Sun of green and `name` are on the battlefield.
fn sunlit(name: &str) -> Game {
    lit(SUN.name, name)
}

/// A game in which `changer`, with green chosen for it, and `name` are on the battlefield.
fn lit(changer: &str, name: &str) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let sun = g.give(g.me, changer, Zone::Hand);
    g.pick(cast(sun));
    g.pass_both();
    g.pick(Opt::Number(GREEN));
    g.give(g.me, name, Zone::Battlefield);
    g
}

/// The green mana left over once `name` has paid for `spell`, which costs one mana.
fn left_over(name: &str, spell: &str) -> i64 {
    left_over_with(SUN.name, name, spell)
}

/// [`left_over`] with `changer` in the place of the Sun.
fn left_over_with(changer: &str, name: &str, spell: &str) -> i64 {
    let mut g = lit(changer, name);
    let spell = g.give(g.me, spell, Zone::Hand);
    g.pick(cast(spell));
    g.s.player(g.me).mana().amounts()[usize::from(GREEN)].to_i64()
}

#[test]
fn a_land_that_makes_the_chosen_color_makes_one_more() {
    assert_eq!(left_over(GROVE.name, SPROUT.name), 1);
    let mut g = sunlit(GROVE.name);
    let buds = g.give(g.me, BUDS.name, Zone::Hand);
    assert!(g.offers_cast(buds));
}

#[test]
fn a_land_of_another_color_makes_what_it_did() {
    assert_eq!(left_over(MARSH.name, DRIP.name), 0);
}

#[test]
fn a_land_ability_with_no_tap_makes_one_more_too() {
    assert_eq!(left_over(WELL.name, SPROUT.name), 1);
}

#[test]
fn a_creature_that_makes_the_chosen_color_makes_what_it_did() {
    assert_eq!(left_over(ELF.name, SPROUT.name), 0);
}

#[test]
fn a_land_tapped_for_the_chosen_color_makes_one_more() {
    let left = |name, spell| left_over_with(GAUNTLET.name, name, spell);
    assert_eq!(left(GROVE.name, SPROUT.name), 1);
    assert_eq!(left(MARSH.name, DRIP.name), 0);
    assert_eq!(left(ELF.name, SPROUT.name), 0);
    // Its mana ability has no {T}, so it is not tapped for mana.
    assert_eq!(left(WELL.name, SPROUT.name), 0);
}

/// The land's controller adds the mana, whoever controls the Gauntlet. The Sun's controller alone
/// adds mana for it.
#[test]
fn the_controller_of_the_land_adds_the_mana_whoever_controls_the_gauntlet() {
    for (changer, offered) in [(GAUNTLET.name, true), (SUN.name, false)] {
        let mut g = lit(changer, MARSH.name);
        g.give(g.them, GROVE.name, Zone::Battlefield);
        let buds = g.give(g.them, BUDS.name, Zone::Hand);
        g.main(g.them);
        assert_eq!(g.offers_cast(buds), offered, "{changer}");
    }
}
