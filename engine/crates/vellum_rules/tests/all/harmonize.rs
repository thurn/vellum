//! Harmonize ([CR 702.180a]), the second keyword of `CastingOption::Reduced` beside emerge: a
//! card cast from its owner's graveyard for its harmonize cost, reduced by the power of up to
//! one untapped creature its caster taps, and exiled however it leaves the stack.
//!
//! [CR 702.180a]: https://yawgatog.com/resources/magic-rules/#R702180a

use vellum_card::effect::build::{counter, lose_life, target};

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::card::{
    Ability, CardDef, CastingOption, Castings, Face, FaceIx, ManaCost, Players, Purpose,
    TargetKind, TargetSpec, Types,
};
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::state::{TurnStep, Zone};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

/// A sorcery for {1}{W}{W} with "Harmonize {5}{W}{W}" that makes each opponent lose 1 life.
static SONG: CardDef = vellum_card::card(
    "Test Harmonize",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::new(1, [2, 0, 0, 0, 0, 0]),
        casting: &[CastingOption::harmonize(ManaCost::new(
            5,
            [2, 0, 0, 0, 0, 0],
        ))],
        abilities: &[Ability::spell().effect(&lose_life(Players::EachOpponent, 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A vanilla 0/1 creature for {1}.
static ZERO: CardDef = vellum_card::card(
    "Test Power Zero",
    &[Face {
        types: Types::CREATURE,
        cost: ManaCost::generic(1),
        power: Some(0),
        toughness: Some(1),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// A vanilla 3/1 creature for {1}.
static THREE: CardDef = vellum_card::card(
    "Test Power Three",
    &[Face {
        types: Types::CREATURE,
        cost: ManaCost::generic(1),
        power: Some(3),
        toughness: Some(1),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// A vanilla 9/1 creature for {1}.
static NINE: CardDef = vellum_card::card(
    "Test Power Nine",
    &[Face {
        types: Types::CREATURE,
        cost: ManaCost::generic(1),
        power: Some(9),
        toughness: Some(1),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Counter target spell." for {0}.
static COUNTER: CardDef = vellum_card::card(
    "Test Harmonize Counter",
    &[Face {
        types: Types::INSTANT,
        cost: ManaCost::NONE,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::one(TargetKind::Spell, Filter::Any)])
            .effect(&counter(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &SONG, &ZERO, &THREE, &NINE, &COUNTER]);

const DECK: &Decklist = &[
    (40, "Test Land"),
    (2, "Test Harmonize"),
    (2, "Test Power Zero"),
    (2, "Test Power Three"),
    (2, "Test Power Nine"),
    (1, "Test Harmonize Counter"),
];

/// The face's one casting option, harmonize.
const HARMONIZE: Castings = Castings::only(0);

/// A cast of `slot` for its harmonize cost.
const fn harmonized(slot: Slot) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: HARMONIZE,
    }
}

/// A game where P0 has `lands` lands and the harmonize card in their graveyard.
fn game(lands: usize) -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for _ in 0..lands {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    let song = g.give(g.me, SONG.name, Zone::Graveyard);
    (g, song)
}

/// The untapped lands P0 controls.
fn untapped_lands(g: &Game) -> usize {
    g.s.battlefield()
        .iter()
        .filter(|&&slot| {
            g.s.controller(slot) == g.me
                && g.s.derived(slot).types.intersects(Types::LAND)
                && !g.s.object(slot).is_tapped()
        })
        .count()
}

fn offered(g: &mut Game, slot: Slot) -> bool {
    index_of(&g.current(), harmonized(slot)).is_some()
}

/// Answers each decision of the cast with its first candidate until its caster has priority.
fn finish_casting(g: &mut Game) {
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
}

/// Answers the tap choice with `answer`, then finishes the cast. A choice of one creature
/// alone, with none not offered, is no choice: the engine answers it.
fn tap(g: &mut Game, answer: Opt) {
    let d = g.current();
    if d.prompt.purpose == Purpose::TapCost {
        g.pick(answer);
    }
    finish_casting(g);
}

#[test]
fn tapping_a_three_power_creature_reduces_the_generic_part_by_three() {
    let (mut g, song) = game(4);
    let three = g.give(g.me, THREE.name, Zone::Battlefield);
    // {5}{W}{W} reduced by 3 is {2}{W}{W}: the four lands pay it.
    assert!(offered(&mut g, song));
    g.pick(harmonized(song));
    tap(&mut g, Opt::Object(three));
    assert_eq!(g.s.object(song).zone(), Zone::Stack);
    assert!(g.s.object(three).is_tapped());
    assert_eq!(untapped_lands(&g), 0);
    g.pass_both();
    assert_eq!(g.s.player(g.them).life(), 19);
    assert_eq!(g.s.object(song).zone(), Zone::Exile);
}

#[test]
fn a_nine_power_creature_reduces_only_the_generic_part() {
    let (mut g, song) = game(3);
    let nine = g.give(g.me, NINE.name, Zone::Battlefield);
    // {5}{W}{W} reduced by 9 is {W}{W}: the colored mana is never reduced.
    g.pick(harmonized(song));
    tap(&mut g, Opt::Object(nine));
    assert_eq!(g.s.object(song).zone(), Zone::Stack);
    assert_eq!(untapped_lands(&g), 1);
}

#[test]
fn tapping_nothing_pays_the_full_cost() {
    let (mut g, song) = game(7);
    let three = g.give(g.me, THREE.name, Zone::Battlefield);
    g.pick(harmonized(song));
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::ChooseUpTo);
    // The creature first, then none last.
    assert_eq!(d.candidates.option(Choice(0)), Some(Opt::Object(three)));
    assert_eq!(d.candidates.option(Choice(1)), Some(Opt::Done));
    tap(&mut g, Opt::Done);
    assert_eq!(g.s.object(song).zone(), Zone::Stack);
    assert!(!g.s.object(three).is_tapped());
    assert_eq!(untapped_lands(&g), 0);
}

#[test]
fn with_no_creature_it_asks_nothing_and_pays_the_full_cost() {
    let (mut g, song) = game(7);
    g.pick(harmonized(song));
    finish_casting(&mut g);
    assert_eq!(g.s.object(song).zone(), Zone::Stack);
    assert_eq!(untapped_lands(&g), 0);
}

#[test]
fn a_zero_power_creature_reduces_nothing() {
    let (mut g, song) = game(6);
    g.give(g.me, ZERO.name, Zone::Battlefield);
    // Six lands can't pay {5}{W}{W}, and a 0-power creature reduces nothing.
    assert!(!offered(&mut g, song));
    g.give(g.me, LAND.name, Zone::Battlefield);
    assert!(offered(&mut g, song));
}

#[test]
fn creatures_are_listed_by_greatest_power_and_none_only_when_the_full_cost_is_payable() {
    let (mut g, song) = game(4);
    let three = g.give(g.me, THREE.name, Zone::Battlefield);
    let nine = g.give(g.me, NINE.name, Zone::Battlefield);
    g.pick(harmonized(song));
    let d = g.current();
    assert_eq!(d.candidates.option(Choice(0)), Some(Opt::Object(nine)));
    assert_eq!(d.candidates.option(Choice(1)), Some(Opt::Object(three)));
    // Four lands can't pay the full {5}{W}{W}, so none is not offered.
    assert_eq!(d.candidates.len(), 2);
}

#[test]
fn a_harmonized_spell_that_is_countered_is_exiled() {
    let (mut g, song) = game(4);
    let three = g.give(g.me, THREE.name, Zone::Battlefield);
    let answer = g.give(g.them, COUNTER.name, Zone::Hand);
    g.pick(harmonized(song));
    tap(&mut g, Opt::Object(three));
    // P0 passes; P1 counters the spell.
    g.choose(Choice(0));
    g.pick(cast(answer));
    finish_casting(&mut g);
    g.pass_both();
    assert_eq!(g.s.player(g.them).life(), 20, "the spell didn't resolve");
    assert_eq!(g.s.object(song).zone(), Zone::Exile);
}

#[test]
fn harmonize_casts_only_from_the_graveyard_with_sorcery_timing() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for _ in 0..7 {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    let song = g.give(g.me, SONG.name, Zone::Hand);
    assert!(!offered(&mut g, song), "harmonize casts from a graveyard");
    let (mut g, song) = game(7);
    g.at(g.me, TurnStep::Upkeep);
    assert!(!offered(&mut g, song), "a sorcery outside a main phase");
}
