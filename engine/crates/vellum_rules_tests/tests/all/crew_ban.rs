//! "Enchanted permanent can't ... crew Vehicles." ([`Governed::Crew`]): such a creature can't be
//! tapped for a crew cost ([CR 702.122b]), and still pays the other costs that ask for total power.
//!
//! [CR 702.122b]: https://yawgatog.com/resources/magic-rules/#R702122b

use vellum_card::prelude::*;
use vellum_card::{ObjectAbility, Subject};

use super::LAND;
use super::cast::{BEAR, Game};
use crate::facade::ids::Slot;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

static VEHICLE: CardDef = card(
    "Test Vehicle",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .power_toughness(3, 3)
        .abilities(&[Ability::crew(2)])],
);

static MOUNT: CardDef = card(
    "Test Mount",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[Ability::saddle(2)])],
);

/// An artifact whose ability costs what crew 2 costs but is no crew ability.
static ENGINE: CardDef = card(
    "Test Engine",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::crew(2)).effect(&gain_life(Players::You, 1))])],
);

static CUFFS: CardDef = card(
    "Test Cuffs",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&ATTACHED_CANT_CREW)])],
);

/// "This creature crews Vehicles as though its power were 2 greater."
static HELMSMAN: CardDef = card(
    "Test Helmsman",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::rule_change(&crews_with(
            Objects::This,
            CrewPower::PlusToCrew(2),
        ))])],
);

/// "This creature crews Vehicles as though its power were doubled."
static PILOT: CardDef = card(
    "Test Pilot",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::rule_change(&crews_with(
            Objects::This,
            CrewPower::Times(2),
        ))])],
);

static WRETCH: CardDef = card(
    "Test Wretch",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(-1, 3)],
);

/// "Whenever a creature becomes tapped, you gain 1 life."
static TAP_WATCHER: CardDef =
    card(
        "Test Tap Watcher",
        &[Face::EMPTY
            .types(Types::ENCHANTMENT)
            .abilities(&[Ability::triggered(&Trigger::becomes_tapped(Subject::A(
                Filter::Types(Types::CREATURE),
            )))
            .effect(&gain_life(Players::You, 1))])],
    );

static CARDS: CardTable = CardTable::new(&[
    &LAND, &BEAR, &VEHICLE, &MOUNT, &ENGINE, &CUFFS, &HELMSMAN, &PILOT, &WRETCH,
]);

static WATCHED_CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &ENGINE, &TAP_WATCHER]);

const DECK: &Decklist = &[
    (20, "Test Land"),
    (8, "Test Bear"),
    (2, "Test Vehicle"),
    (2, "Test Mount"),
    (2, "Test Engine"),
    (2, "Test Cuffs"),
    (2, "Test Helmsman"),
    (2, "Test Pilot"),
    (2, "Test Wretch"),
];

const WATCHED_DECK: &Decklist = &[
    (20, "Test Land"),
    (8, "Test Bear"),
    (2, "Test Engine"),
    (2, "Test Tap Watcher"),
];

const fn first_ability(slot: Slot) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::own(0),
    }
}

fn offers(g: &mut Game, slot: Slot) -> bool {
    let d = g.current();
    d.kind == DecisionKind::Priority
        && (0..d.len()).any(|i| d.candidates.option(Choice::at(i)) == Some(first_ability(slot)))
}

/// A game with a creature that can't crew: it and the permanent named `payee`, whose ability asks
/// for total power 2.
fn game(payee: &str) -> (Game, Slot, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let payee = g.give(me, payee, Zone::Battlefield);
    let bear = g.give(me, "Test Bear", Zone::Battlefield);
    let cuffs = g.give(me, "Test Cuffs", Zone::Battlefield);
    g.s.board().attach(cuffs, bear);
    (g, payee, bear)
}

#[test]
fn a_creature_that_cant_crew_pays_no_crew_cost() {
    let (mut g, vehicle, bear) = game("Test Vehicle");
    assert!(!offers(&mut g, vehicle));

    // Another creature crews, and the one that can't is never offered.
    let me = g.me;
    let other = g.give(me, "Test Bear", Zone::Battlefield);
    assert!(offers(&mut g, vehicle));
    g.pick(first_ability(vehicle));
    if g.current().kind == DecisionKind::ChooseObject {
        assert_eq!(g.current().len(), 1);
        g.pick_object(other);
    }
    assert!(g.s.object(other).is_tapped() && !g.s.object(bear).is_tapped());
}

#[test]
fn a_creature_that_cant_crew_saddles_and_pays_other_costs() {
    for payee in ["Test Mount", "Test Engine"] {
        let (mut g, payee, _) = game(payee);
        assert!(offers(&mut g, payee));
    }
}

/// A power doubled for crewing pays crew 2 with 1 power, and neither a saddle cost nor another.
#[test]
fn a_doubled_power_crews_and_does_not_saddle() {
    let pays = ["Test Vehicle", "Test Mount", "Test Engine"].map(|payee| {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        let me = g.me;
        let payee = g.give(me, payee, Zone::Battlefield);
        g.give(me, "Test Pilot", Zone::Battlefield);
        offers(&mut g, payee)
    });
    assert_eq!(pays, [true, false, false]);
}

/// What a creature crews with is for crew costs, so it adds only its power to another cost.
#[test]
fn a_cost_that_is_not_crews_counts_a_creatures_own_power() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let vehicle = g.give(me, "Test Vehicle", Zone::Battlefield);
    let engine = g.give(me, "Test Engine", Zone::Battlefield);
    let first = g.give(me, "Test Helmsman", Zone::Battlefield);
    assert!(offers(&mut g, vehicle) && !offers(&mut g, engine));
    let second = g.give(me, "Test Helmsman", Zone::Battlefield);
    g.pick(first_ability(engine));
    while g.current().kind == DecisionKind::ChooseObject {
        g.choose(Choice(0));
    }
    assert!(g.s.object(first).is_tapped() && g.s.object(second).is_tapped());
}

/// With a "becomes tapped" trigger in the game, a second creature may still be tapped after the
/// first has already paid the whole total power cost.
#[test]
fn a_tap_trigger_offers_more_creatures_past_the_total() {
    let mut g = Game::with(&WATCHED_CARDS, WATCHED_DECK, Profile::EXACT);
    let me = g.me;
    let engine = g.give(me, "Test Engine", Zone::Battlefield);
    let _watcher = g.give(me, "Test Tap Watcher", Zone::Battlefield);
    let bears = [(); 2].map(|()| g.give(me, "Test Bear", Zone::Battlefield));
    g.pick(first_ability(engine));
    if g.current().kind == DecisionKind::ChooseObject {
        g.pick_object(bears[0]);
    }
    assert_eq!(g.current().kind, DecisionKind::ChooseUpTo);
    let untapped = bears
        .into_iter()
        .find(|&b| !g.s.object(b).is_tapped())
        .unwrap();
    g.pick(Opt::Object(untapped));
    assert!(g.s.object(bears[0]).is_tapped() && g.s.object(bears[1]).is_tapped());
}

/// Without a "becomes tapped" trigger or crew-reading card, paying the full total ends the cost
/// without asking to tap another creature.
#[test]
fn without_a_tap_trigger_no_more_creatures_are_offered_past_the_total() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let engine = g.give(me, "Test Engine", Zone::Battlefield);
    let bears = [(); 2].map(|()| g.give(me, "Test Bear", Zone::Battlefield));
    g.pick(first_ability(engine));
    if g.current().kind == DecisionKind::ChooseObject {
        g.pick_object(bears[0]);
    }
    assert_eq!(g.current().kind, DecisionKind::Priority);
    let tapped = bears
        .into_iter()
        .filter(|&b| g.s.object(b).is_tapped())
        .count();
    assert_eq!(tapped, 1);
}

/// Its power would be taken from the total, so a creature with power below 0 is not offered.
#[test]
fn a_creature_with_negative_power_does_not_pay_a_total() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let engine = g.give(me, "Test Engine", Zone::Battlefield);
    let wretch = g.give(me, "Test Wretch", Zone::Battlefield);
    let bears = [(); 2].map(|()| g.give(me, "Test Bear", Zone::Battlefield));
    g.pick(first_ability(engine));
    if g.current().kind == DecisionKind::ChooseObject {
        assert!(super::cast::object_index(&g.current(), wretch).is_none());
        g.pick_object(bears[0]);
    }
    assert!(g.s.object(bears[0]).is_tapped());
}
