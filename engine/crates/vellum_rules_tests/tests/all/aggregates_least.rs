//! "The least power among creatures" (`Amount::Least`), with test-only cards: a sorcery that
//! destroys its target if no creature has less power.
//!
//! Implements: none. Exercises CR 107.1b and CR 608.2h.

use vellum_card::prelude::*;
use vellum_card::{Comparison, Modification, Stat};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Profile, Slot};

const CREATURES: Objects = permanents(creature());

/// "Destroy target creature if it has the least power or is tied for least power among creatures on
/// the battlefield."
static BANQUET: CardDef = card(
    "Test Banquet",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&if_then(
                Condition::Compare(
                    Amount::Power(target()),
                    Comparison::AtMost,
                    Amount::Least(Stat::Power, &CREATURES),
                ),
                &destroy(target()),
            ))])],
);
/// "Target creature gets +5/+0 until end of turn."
static PUMP: CardDef = card(
    "Test Pump",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(5, 0)],
                Duration::EndOfTurn,
            ))])],
);

const fn body(power: i8) -> Face {
    Face::EMPTY.types(Types::CREATURE).power_toughness(power, 4)
}
static THREE: CardDef = card("Test Three", &[body(3)]);
static ZERO: CardDef = card("Test Zero", &[body(0)]);
static MINUS_ONE: CardDef = card("Test Minus One", &[body(-1)]);

static CARDS: CardTable = CardTable::new(&[&LAND, &BANQUET, &PUMP, &THREE, &ZERO, &MINUS_ONE]);
const DECK: &Decklist = &[
    (24, "Test Land"),
    (2, "Test Banquet"),
    (2, "Test Pump"),
    (4, "Test Three"),
    (4, "Test Zero"),
    (4, "Test Minus One"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Casts `name` from my hand at `target`.
fn aim(g: &mut Game, name: &str, target: Slot) {
    let spell = g.give(g.me, name, Zone::Hand);
    g.pick(cast(spell));
    if g.current().kind != DecisionKind::Priority {
        g.pick_object(target);
    }
}

fn died(g: &Game, slot: Slot) -> bool {
    g.s.object(slot).zone() == Zone::Graveyard
}

/// Whether the sorcery destroys my creature `mine` while my opponent has `theirs`.
fn destroys(mine: &str, theirs: &str) -> bool {
    let mut g = game();
    let target = g.give(g.me, mine, Zone::Battlefield);
    let other = g.give(g.them, theirs, Zone::Battlefield);
    aim(&mut g, "Test Banquet", target);
    g.pass_both();
    assert!(!died(&g, other), "only the target may be destroyed");
    died(&g, target)
}

#[test]
fn the_least_power_is_of_all_creatures_whoever_controls_them() {
    assert!(destroys("Test Zero", "Test Three"));
    assert!(!destroys("Test Three", "Test Zero"));
}

#[test]
fn a_tie_for_the_least_power_counts() {
    assert!(destroys("Test Three", "Test Three"));
}

#[test]
fn a_negative_power_is_less_than_zero() {
    assert!(destroys("Test Minus One", "Test Zero"));
    assert!(!destroys("Test Zero", "Test Minus One"));
}

/// The powers are compared as the spell resolves.
#[test]
fn a_power_raised_in_response_is_read_as_the_spell_resolves() {
    for (raises_the_target, dies) in [(true, false), (false, true)] {
        let mut g = game();
        let target = g.give(g.me, "Test Three", Zone::Battlefield);
        let other = g.give(g.them, "Test Zero", Zone::Battlefield);
        let banquet_target = if raises_the_target { other } else { target };
        aim(&mut g, "Test Banquet", banquet_target);
        aim(&mut g, "Test Pump", other);
        g.pass_both();
        g.pass_both();
        assert_eq!(died(&g, banquet_target), dies);
    }
}
