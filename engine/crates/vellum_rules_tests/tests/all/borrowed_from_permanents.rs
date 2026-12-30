//! "As long as an opponent controls a creature with flying not named [this], this creature has flying.
//! The same is true for first strike, trample, and protection from any color."
//! ([`Modification::BorrowKeywords`] and [`Modification::BorrowColorProtection`] of
//! [`LentFrom::Battlefield`]): what those creatures have as layer 6 applies, after every effect of
//! that layer that changes it (see CR 613.8a).

use vellum_card::Protection;
use vellum_card::prelude::*;

use super::LAND;
use super::cast::{BEAR, Game};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::{CardTable, Decklist, Profile};

const THEIRS: LentFrom = LentFrom::Battlefield(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::EachOpponent),
    Filter::Not(&Filter::Named("Test Borrower")),
]));
static BORROWER: CardDef = card(
    "Test Borrower",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(3, 4)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[
                Modification::BorrowKeywords {
                    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
                    from: &THEIRS,
                },
                Modification::BorrowColorProtection(&THEIRS),
            ],
        })])],
);

const fn protects(from: Protection) -> Modification {
    Modification::AddProtection(from)
}

/// Protection from red, printed.
static RED_WARD: CardDef = card(
    "Test Red Ward",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[protects(Protection::Colors(Colors::RED))],
        })])],
);
/// Protection from creatures, which is no color.
static CHAPLAIN: CardDef = card(
    "Test Chaplain",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[protects(Protection::From(&Filter::Types(Types::CREATURE)))],
        })])],
);
/// "Each creature has protection from each of its colors", which no list of colors says.
static FELLOWSHIP: CardDef = card(
    "Test Fellowship",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Types(Types::CREATURE)),
            condition: None,
            modifications: &[protects(Protection::ColorsOf(&Objects::Those))],
        })])],
);
static BLUE_CREATURE: CardDef = card(
    "Test Blue Creature",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .colors(Colors::BLUE)
        .power_toughness(1, 1)],
);
/// "Creatures you control have flying."
static WINDS: CardDef = card(
    "Test Winds",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        })])],
);
/// "Creatures lose all abilities."
static HUSH: CardDef = card(
    "Test Hush",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Types(Types::CREATURE)),
            condition: None,
            modifications: &[Modification::LoseAllAbilities],
        })])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &BEAR,
    &BORROWER,
    &RED_WARD,
    &CHAPLAIN,
    &FELLOWSHIP,
    &BLUE_CREATURE,
    &WINDS,
    &HUSH,
]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (4, BEAR.name),
    (4, BORROWER.name),
    (2, RED_WARD.name),
    (2, CHAPLAIN.name),
    (2, FELLOWSHIP.name),
    (2, BLUE_CREATURE.name),
    (2, WINDS.name),
    (2, HUSH.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Whether the permanent in `slot` has flying, and the colors it has protection from.
fn has(g: &mut Game, slot: Slot) -> (bool, Colors) {
    vellum_rules::continuous::layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();
    g.s.check_invariants(&g.t).unwrap();
    let protection = g.s.protection(g.s.permanent_at(slot).unwrap());
    (
        g.s.keywords(&g.t, slot).contains(Keywords::FLYING),
        protection.colors(),
    )
}

/// The effect that gives their creatures flying is newer than the borrower, which waits for it all the
/// same (see CR 613.8b).
#[test]
fn a_keyword_is_borrowed_from_a_permanent_that_a_newer_effect_gives_it() {
    let mut g = game();
    let borrower = g.give(g.me, BORROWER.name, Zone::Battlefield);
    g.give(g.them, BEAR.name, Zone::Battlefield);
    assert_eq!(has(&mut g, borrower), (false, Colors::NONE));
    g.give(g.them, WINDS.name, Zone::Battlefield);
    assert_eq!(has(&mut g, borrower), (true, Colors::NONE));
}

/// Neither its controller's creatures nor those of its own name lend anything, though each has
/// flying.
#[test]
fn nothing_is_borrowed_from_your_creatures_or_from_namesakes() {
    let mut g = game();
    let mine = g.give(g.me, BORROWER.name, Zone::Battlefield);
    let theirs = g.give(g.them, BORROWER.name, Zone::Battlefield);
    g.give(g.me, RED_WARD.name, Zone::Battlefield);
    assert_eq!(has(&mut g, mine), (false, Colors::NONE));
    assert_eq!(has(&mut g, theirs), (false, Colors::RED));
}

#[test]
fn only_protection_from_colors_is_borrowed() {
    let mut g = game();
    let borrower = g.give(g.me, BORROWER.name, Zone::Battlefield);
    g.give(g.them, CHAPLAIN.name, Zone::Battlefield);
    assert_eq!(has(&mut g, borrower), (false, Colors::NONE));
    let types = |g: &Game| g.s.protection(g.s.permanent_at(borrower).unwrap()).types();
    assert_eq!(types(&g), Types::NONE);
    g.give(g.them, RED_WARD.name, Zone::Battlefield);
    assert_eq!(has(&mut g, borrower), (false, Colors::RED));
    assert_eq!(types(&g), Types::NONE);
}

/// Their blue creature has protection from blue, which the borrower takes. The borrower is colorless,
/// so the effect gives it none of its own.
#[test]
fn protection_from_each_of_its_colors_is_borrowed_as_those_colors() {
    let mut g = game();
    let borrower = g.give(g.me, BORROWER.name, Zone::Battlefield);
    g.give(g.them, BLUE_CREATURE.name, Zone::Battlefield);
    assert_eq!(has(&mut g, borrower), (false, Colors::NONE));
    g.give(g.me, FELLOWSHIP.name, Zone::Battlefield);
    assert_eq!(has(&mut g, borrower), (false, Colors::BLUE));
}

/// A creature that has lost its abilities lends none, and a borrower that has lost its own borrows
/// none.
#[test]
fn nothing_is_borrowed_once_abilities_are_lost() {
    let mut g = game();
    let borrower = g.give(g.me, BORROWER.name, Zone::Battlefield);
    g.give(g.them, RED_WARD.name, Zone::Battlefield);
    assert_eq!(has(&mut g, borrower), (false, Colors::RED));
    g.give(g.me, HUSH.name, Zone::Battlefield);
    assert_eq!(has(&mut g, borrower), (false, Colors::NONE));
}
