//! "Creature that crewed it this turn" (CR 702.122b), which a creature that only saddled it (CR
//! 702.171c) or was tapped for another cost is not, with test-only cards.

use vellum_card::prelude::*;
use vellum_card::{ObjectAbility, SubtypeWords, Subtypes};

use super::LAND;
use super::cast::Game;
use crate::facade::ids::Slot;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

const MARK: u8 = 0;
const CREW: u8 = 1;
const SADDLE: u8 = 2;
const ENGINE: u8 = 3;

/// An artifact with "{0}: Put a +1/+1 counter on each creature that crewed this Vehicle this turn.",
/// "Crew 1", "Saddle 1" and an ability with a cost shaped like that of crew 1.
static HYBRID: CardDef = card(
    "Test Hybrid",
    &[Face {
        types: Types::ARTIFACT,
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Vehicle, Subtype::Mount])),
        power: Some(3),
        toughness: Some(3),
        abilities: &[
            Ability::activated(Cost::NONE).effect(&add_counters(
                permanents(Filter::All(&[creature(), Filter::CrewedThisThisTurn])),
                CounterKind::PlusOne,
                1,
            )),
            Ability::crew(1),
            Ability::saddle(1),
            Ability::activated(Cost::crew(1)).effect(&gain_life(Players::You, 1)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A 1/1.
static PILOT: CardDef = card(
    "Test Pilot",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &HYBRID, &PILOT]);
const DECK: &Decklist = &[(20, "Test Land"), (2, "Test Hybrid"), (4, "Test Pilot")];

/// A game with a Hybrid and a Pilot on the battlefield.
fn game() -> (Game, Slot, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let hybrid = g.give(me, HYBRID.name, Zone::Battlefield);
    let pilot = g.give(me, PILOT.name, Zone::Battlefield);
    (g, hybrid, pilot)
}

/// Activates the ability of the Hybrid numbered `ability`, its cost paid with the one creature
/// that can pay it.
fn activate(g: &mut Game, hybrid: Slot, ability: u8) {
    g.pick(Opt::Activate {
        slot: hybrid,
        ability: ObjectAbility::own(ability),
    });
    // The first answer taps no more creatures than the cost needs.
    if g.current().kind == DecisionKind::ChooseUpTo {
        g.choose(Choice(0));
    }
}

fn resolve_all(g: &mut Game) {
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
}

fn power(g: &Game, slot: Slot) -> i64 {
    i64::from(g.s.derived(slot).power)
}

/// The Pilot's power after `ability` was paid with it and then the Hybrid marked what crewed it:
/// 2 if the Pilot did.
fn marked_after(ability: u8) -> i64 {
    let (mut g, hybrid, pilot) = game();
    activate(&mut g, hybrid, ability);
    resolve_all(&mut g);
    activate(&mut g, hybrid, MARK);
    resolve_all(&mut g);
    power(&g, pilot)
}

#[test]
fn only_the_crew_cost_crews() {
    assert_eq!(marked_after(CREW), 2);
    assert_eq!(marked_after(SADDLE), 1, "saddling is not crewing");
    assert_eq!(
        marked_after(ENGINE),
        1,
        "another cost that taps creatures is not crewing"
    );
}

/// What another Hybrid was crewed by is nothing to this one.
#[test]
fn another_vehicle_does_not_name_the_crew() {
    let (mut g, hybrid, pilot) = game();
    let me = g.me;
    let other = g.give(me, HYBRID.name, Zone::Battlefield);
    activate(&mut g, hybrid, CREW);
    resolve_all(&mut g);
    activate(&mut g, other, MARK);
    resolve_all(&mut g);
    assert_eq!(power(&g, pilot), 1);
}

/// Who controls the creature now does not matter.
#[test]
fn a_stolen_creature_still_crewed_it() {
    let (mut g, hybrid, pilot) = game();
    activate(&mut g, hybrid, CREW);
    resolve_all(&mut g);
    let them = g.them;
    g.s.board().set_controller(pilot, them);
    activate(&mut g, hybrid, MARK);
    resolve_all(&mut g);
    assert_eq!(power(&g, pilot), 2);
}

/// The ability exists without its source (see CR 113.7a), which still names its crew.
#[test]
fn a_vehicle_that_has_left_names_its_crew() {
    let (mut g, hybrid, pilot) = game();
    activate(&mut g, hybrid, CREW);
    resolve_all(&mut g);
    activate(&mut g, hybrid, MARK);
    crate::facade::replacement::event::move_one(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        hybrid,
        Zone::Graveyard,
        crate::facade::replacement::event::Reason::Effect,
    )
    .unwrap();
    resolve_all(&mut g);
    assert_eq!(power(&g, pilot), 2);
}

/// "This turn" ends with the turn: on its controller's next one, the Hybrid names nothing.
#[test]
fn the_turn_that_ends_forgets_the_crew() {
    let (mut g, hybrid, pilot) = game();
    let me = g.me;
    activate(&mut g, hybrid, CREW);
    resolve_all(&mut g);
    while g.s.turn().active() == me {
        g.decide();
        g.choose(Choice(0));
    }
    g.main(me);
    activate(&mut g, hybrid, MARK);
    resolve_all(&mut g);
    assert_eq!(power(&g, pilot), 1);
}
