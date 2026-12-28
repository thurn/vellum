//! Beam me up (CR 702.196) with test-only cards: an instant or sorcery card is cast from its
//! owner's graveyard for the cost and the return of a creature its caster controls, keeps its
//! timing, and is exiled as it leaves the stack.

use vellum_card::effect::build::{counter, gain_life, target, you};

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::card::{
    Ability, CardDef, CastingOption, Castings, Face, FaceIx, ManaCost, TargetKind, TargetSpec,
    Types,
};
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::state::{TurnStep, Zone};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

const BEAM: CastingOption = CastingOption::beam_me_up(ManaCost::generic(2));

/// A sorcery that costs {1}, with "You gain 1 life." and "Beam me up {2}".
static SIGNAL: CardDef = vellum_card::card(
    "Test Beam Signal",
    &[Face::EMPTY
        .cost(ManaCost::generic(1))
        .types(Types::SORCERY)
        .casting(&[BEAM])
        .abilities(&[Ability::spell().effect(&gain_life(you(), 1))])],
);
/// A creature card with "Beam me up {2}", whose spell would be neither an instant nor a sorcery.
static CREW: CardDef = vellum_card::card(
    "Test Beam Crew",
    &[Face::EMPTY
        .cost(ManaCost::generic(1))
        .types(Types::CREATURE)
        .casting(&[BEAM])
        .power_toughness(2, 2)],
);
/// A vanilla 2/2.
static BEAR: CardDef = vellum_card::card(
    "Test Beam Bear",
    &[Face::EMPTY
        .cost(ManaCost::generic(4))
        .types(Types::CREATURE)
        .power_toughness(2, 2)],
);
/// "Counter target spell." for {0}.
static COUNTER: CardDef = vellum_card::card(
    "Test Beam Counter",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .targeting(&[TargetSpec::one(TargetKind::Spell, Filter::Any)])
            .effect(&counter(target()))])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &SIGNAL, &CREW, &BEAR, &COUNTER]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (2, SIGNAL.name),
    (2, CREW.name),
    (2, BEAR.name),
    (2, COUNTER.name),
];

/// The cast of `slot` for the first option its face lists, beam me up.
const fn beamed(slot: Slot) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    }
}

/// A game in P0's main phase, where they control `lands` lands.
fn game(lands: usize) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for _ in 0..lands {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    g
}

fn offered(g: &mut Game, slot: Slot) -> bool {
    index_of(&g.current(), beamed(slot)).is_some()
}

/// Answers each decision of the cast with its first candidate until its caster has priority.
fn finish_casting(g: &mut Game) {
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
}

#[test]
fn a_beamed_spell_costs_its_mana_and_an_untapped_creature_and_is_exiled() {
    let mut g = game(2);
    let spell = g.give(g.me, SIGNAL.name, Zone::Graveyard);
    assert!(!offered(&mut g, spell), "no creature to return");
    g.give(g.them, BEAR.name, Zone::Battlefield);
    assert!(!offered(&mut g, spell), "only an opponent's creature");
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    assert!(offered(&mut g, spell));
    assert!(
        index_of(&g.current(), cast(spell)).is_none(),
        "not for its mana cost from a graveyard"
    );
    g.pick(beamed(spell));
    finish_casting(&mut g);
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
    assert_eq!(g.s.object(bear).zone(), Zone::Hand);
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 21);
    assert_eq!(g.s.object(spell).zone(), Zone::Exile);
}

#[test]
fn beam_me_up_is_not_offered_without_its_mana() {
    // One land pays the mana cost of {1}, but not the beam me up cost of {2}.
    let mut g = game(1);
    let spell = g.give(g.me, SIGNAL.name, Zone::Graveyard);
    g.give(g.me, BEAR.name, Zone::Battlefield);
    assert!(!offered(&mut g, spell));
}

#[test]
fn a_creature_returned_goes_to_its_owners_hand() {
    let mut g = game(2);
    let spell = g.give(g.me, SIGNAL.name, Zone::Graveyard);
    let stolen = g.give(g.them, BEAR.name, Zone::Battlefield);
    g.s.board().set_controller(stolen, g.me);
    g.s.board().set_tapped(stolen, true);
    assert!(offered(&mut g, spell), "a tapped creature can be returned");
    let held = g.s.hand_size(g.them);
    g.pick(beamed(spell));
    finish_casting(&mut g);
    assert_eq!(g.s.object(stolen).zone(), Zone::Hand);
    assert_eq!(g.s.hand_size(g.them), held + 1);
}

#[test]
fn a_beamed_spell_that_is_countered_is_exiled() {
    let mut g = game(2);
    let spell = g.give(g.me, SIGNAL.name, Zone::Graveyard);
    g.give(g.me, BEAR.name, Zone::Battlefield);
    let answer = g.give(g.them, COUNTER.name, Zone::Hand);
    g.pick(beamed(spell));
    finish_casting(&mut g);
    // P0 passes; P1 counters the spell.
    g.choose(Choice(0));
    g.pick(cast(answer));
    finish_casting(&mut g);
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 20, "the spell didn't resolve");
    assert_eq!(g.s.object(spell).zone(), Zone::Exile);
}

#[test]
fn from_the_hand_it_is_cast_only_for_its_mana_cost_and_is_not_exiled() {
    let mut g = game(2);
    let spell = g.give(g.me, SIGNAL.name, Zone::Hand);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    assert!(!offered(&mut g, spell));
    g.pick(cast(spell));
    finish_casting(&mut g);
    g.pass_both();
    assert_eq!(g.s.object(bear).zone(), Zone::Battlefield);
    assert_eq!(g.s.object(spell).zone(), Zone::Graveyard);
}

#[test]
fn beam_me_up_keeps_sorcery_timing() {
    let mut g = game(2);
    let spell = g.give(g.me, SIGNAL.name, Zone::Graveyard);
    g.give(g.me, BEAR.name, Zone::Battlefield);
    g.at(g.me, TurnStep::Upkeep);
    assert!(!offered(&mut g, spell), "a sorcery outside a main phase");
}

/// See CR 702.196a: "if the resulting spell is an instant or sorcery spell".
#[test]
fn a_creature_card_is_not_beamed_up() {
    let mut g = game(2);
    let crew = g.give(g.me, CREW.name, Zone::Graveyard);
    g.give(g.me, BEAR.name, Zone::Battlefield);
    assert!(!offered(&mut g, crew));
}
