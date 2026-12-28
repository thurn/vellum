//! "Any color that a land an opponent controls could produce" (`Kinds::ColorsCouldProduce`), with
//! test-only cards.
//!
//! Implements: none. Exercises CR 105.1 and CR 106.7.

use vellum_card::prelude::*;
use vellum_card::{ManaSet, Term};

use super::LAND;
use super::cast::Game;
use crate::facade::bitboard::Bitboard;
use crate::facade::mana;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Profile};

static THEIR_LANDS: Filter = Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Whose(&Players::EachOpponent),
]);
static YOUR_LANDS: Filter =
    Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]);
static ORCHARD_TERMS: [Term; 1] = [Term::colors_could_produce(&THEIR_LANDS)];
static POOL_TERMS: [Term; 1] = [Term::could_produce(&YOUR_LANDS)];

const fn land(abilities: &'static [Ability]) -> Face {
    Face::EMPTY.types(Types::LAND).abilities(abilities)
}

/// "{T}: Add one mana of any color that a land an opponent controls could produce."
static ORCHARD: CardDef = card(
    "Test Orchard",
    &[land(&[Ability::mana_of(Cost::TAP, &ORCHARD_TERMS)])],
);
/// "{T}: Add one mana of any type that a land you control could produce."
static POOL: CardDef = card(
    "Test Pool",
    &[land(&[Ability::mana_of(Cost::TAP, &POOL_TERMS)])],
);
static WASTES: CardDef = card(
    "Test Wastes",
    &[land(&[Ability::tap_for_mana(ManaSet::of(
        ManaColor::Colorless,
        1,
    ))])],
);
static FOREST: CardDef = card(
    "Test Green Land",
    &[land(&[Ability::tap_for_mana(ManaSet::of(
        ManaColor::Green,
        1,
    ))])],
);

static GROVE: CardDef = card(
    "Test Grove",
    &[land(&[Ability::tap_for_mana(ManaSet::of(
        ManaColor::Green,
        2,
    ))])],
);
/// An artifact with the orchard's ability, whose own mana no effect about lands replaces.
static STONE: CardDef = card(
    "Test Stone",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::mana_of(Cost::TAP, &ORCHARD_TERMS)])],
);

const fn replacing(change: &'static [Ability]) -> Face {
    Face::EMPTY.types(Types::ENCHANTMENT).abilities(change)
}

/// "If a land is tapped for mana, it produces {B} instead of any other type and amount."
static BLIGHT: CardDef = card(
    "Test Blight",
    &[replacing(&[Ability::mana_change(
        &ManaChange::ReplaceIfAtLeast {
            tapped: Filter::Types(Types::LAND),
            min_amount: 1,
            replacement: ManaSet::one(ManaColor::Black),
        },
    )])],
);
/// "If a land is tapped for two or more mana, it produces {R} instead of any other type and
/// amount."
static LIMIT: CardDef = card(
    "Test Limit",
    &[replacing(&[Ability::mana_change(
        &ManaChange::ReplaceIfAtLeast {
            tapped: Filter::Types(Types::LAND),
            min_amount: 2,
            replacement: ManaSet::one(ManaColor::Red),
        },
    )])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &ORCHARD, &POOL, &WASTES, &FOREST, &GROVE, &STONE, &BLIGHT, &LIMIT,
]);
const DECK: &Decklist = &[
    (20, "Test Land"),
    (5, "Test Orchard"),
    (5, "Test Pool"),
    (5, "Test Wastes"),
    (5, "Test Green Land"),
    (5, "Test Grove"),
    (5, "Test Stone"),
    (5, "Test Blight"),
    (5, "Test Limit"),
];

/// The symbols, each asked alone, that the player with the lands `mine` can pay for while their
/// opponent has the lands `theirs`. The payment, its plans and the reference agree on each.
fn pays(mine: &[&str], theirs: &[&str]) -> String {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for name in mine {
        g.give(g.me, name, Zone::Battlefield);
    }
    for name in theirs {
        g.give(g.them, name, Zone::Battlefield);
    }
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();
    let mut paid = String::new();
    for symbol in ["{W}", "{U}", "{B}", "{R}", "{G}", "{C}"] {
        let cost = vellum_card::mana(symbol);
        let none = mana::Paying::NOTHING;
        let pays = mana::Funds::of(&g.s, &g.t, g.me).unwrap().pays_for(
            &g.s,
            &g.t,
            cost,
            Bitboard::EMPTY,
            none,
        );
        let expected = crate::facade::reference::reference_sequences(&g.s, &g.t, g.me, cost);
        assert_eq!(
            Some(pays),
            expected,
            "{symbol} with {mine:?} and {theirs:?}"
        );
        let plans = mana::plans(
            &g.s,
            &g.t,
            &mut Sink::off(),
            g.me,
            cost,
            Bitboard::EMPTY,
            false,
            none,
        );
        assert_eq!(!plans.unwrap().is_empty(), pays, "{symbol}");
        if pays {
            paid.push_str(symbol);
        }
    }
    paid
}

#[test]
fn it_makes_the_colors_of_an_opponents_lands_and_not_of_its_controllers() {
    assert_eq!(pays(&["Test Orchard"], &["Test Green Land"]), "{G}");
    assert_eq!(pays(&["Test Orchard"], &[]), "");
}

#[test]
fn it_never_makes_colorless_mana() {
    assert_eq!(pays(&["Test Orchard"], &["Test Wastes"]), "");
    assert_eq!(
        pays(&["Test Orchard"], &["Test Wastes", "Test Green Land"]),
        "{G}"
    );
    // The land that asks for any type does make it.
    assert_eq!(pays(&["Test Pool", "Test Wastes"], &[]), "{C}");
}

/// CR 106.7: "taking into account any applicable replacement effects in any possible order." Neither
/// oracle, `XMage` nor Forge, takes them into account, so no scenario that they play says this.
#[test]
fn what_a_land_could_produce_is_what_replacement_effects_leave_it() {
    assert_eq!(pays(&["Test Stone"], &["Test Green Land"]), "{G}");
    let blighted = ["Test Green Land", "Test Blight"];
    assert_eq!(pays(&["Test Stone"], &blighted), "{B}");
    // One mana is below the least amount that this effect replaces.
    let limited = ["Test Green Land", "Test Limit"];
    assert_eq!(pays(&["Test Stone"], &limited), "{G}");
    assert_eq!(pays(&["Test Stone"], &["Test Grove", "Test Limit"]), "{R}");
}

/// The ruling of February 1, 2009: "Lands that produce mana based only on what other lands “could
/// produce” won't help each other unless some other land allows one of them to actually produce
/// some type of mana."
#[test]
fn two_that_read_each_other_make_nothing_until_another_land_does() {
    let theirs = ["Test Orchard", "Test Pool"];
    assert_eq!(pays(&["Test Orchard"], &["Test Orchard"]), "");
    assert_eq!(pays(&["Test Orchard"], &theirs), "");
    // My Green Land gives their Orchard {G}, and it gives my Orchard {G}: my two lands make two.
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for name in ["Test Green Land", "Test Orchard"] {
        g.give(g.me, name, Zone::Battlefield);
    }
    for name in theirs {
        g.give(g.them, name, Zone::Battlefield);
    }
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();
    for (player, symbols, pays) in [
        (g.me, "{G}{G}", true),
        (g.me, "{G}{G}{G}", false),
        (g.me, "{G}{C}", false),
        (g.them, "{G}{G}", true),
    ] {
        let funds = mana::Funds::of(&g.s, &g.t, player).unwrap();
        let cost = vellum_card::mana(symbols);
        assert_eq!(
            funds.pays_for(&g.s, &g.t, cost, Bitboard::EMPTY, mana::Paying::NOTHING),
            pays,
            "{symbols}"
        );
    }
}
