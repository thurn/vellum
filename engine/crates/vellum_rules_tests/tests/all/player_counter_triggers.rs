//! "Whenever you get one or more {E}" (`TriggerEvent::GetsCounters`): once for each time a
//! player gets counters, however many at once (CR 603.2c), for "that much" (the number got).
//! Paying counters is not getting them.
//!
//! The listener makes each opponent lose "that much" life, so the triggers waiting say how
//! often it triggered and the opponent's life total for how much.

use vellum_card::definition::Shape;
use vellum_card::effect::build::{add_player_counters, sequence};
use vellum_card::{
    Ability, Amount, CardDef, Cost, CostPart, CounterKind, Effect, Face, ObjectAbility, Players,
    Trigger, Types,
};

use super::events::resolve_all;
use super::{LAND, cast::Game};
use crate::facade::decision::DecisionKind;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Opt, Profile};

const ENERGY: CounterKind = CounterKind::Energy;

/// "Whenever you get one or more {E}, each opponent loses that much life."
static LISTENER: CardDef = CardDef {
    name: "Test Energy Listener",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[
            Ability::triggered(&const { Trigger::gets_counters(Players::You, ENERGY) }).effect(
                &Effect::LoseLife {
                    player: Players::EachOpponent,
                    amount: Amount::Carried,
                },
            ),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static DEVICE: CardDef = CardDef {
    name: "Test Energy Source",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::activated(Cost::NONE).effect(&add_player_counters(Players::You, ENERGY, 3)),
            Ability::activated(Cost::NONE).effect(&sequence(&[
                add_player_counters(Players::You, ENERGY, 1),
                add_player_counters(Players::You, ENERGY, 2),
            ])),
            Ability::activated(Cost::NONE).effect(&add_player_counters(
                Players::EachOpponent,
                ENERGY,
                2,
            )),
            Ability::activated(Cost::of_parts(&[CostPart::PayCounters(ENERGY, 2)])).effect(
                &Effect::GainLife {
                    player: Players::You,
                    amount: Amount::Fixed(1),
                },
            ),
            Ability::activated(Cost::NONE).effect(&Effect::Proliferate),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[&LAND, &LISTENER, &DEVICE]);
const DECK: &Decklist = &[
    (40, "Test Land"),
    (2, "Test Energy Listener"),
    (2, "Test Energy Source"),
];

fn game() -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.me, LISTENER.name, Zone::Battlefield);
    let device = g.give(g.me, DEVICE.name, Zone::Battlefield);
    (g, device)
}

/// Activates the source's ability `index` and passes until it resolves.
fn activate(g: &mut Game, device: Slot, index: u8) {
    g.pick(Opt::Activate {
        slot: device,
        ability: ObjectAbility::own(index),
    });
    g.pass_both();
}

/// How many triggered abilities wait, on the stack or to be put there.
fn waiting(g: &Game) -> usize {
    g.s.stack().len() + g.s.triggers().len()
}

/// Resolves what waits and returns the opponent's life total.
fn their_life(g: &mut Game) -> i16 {
    resolve_all(&g.t, &mut g.s, &mut g.x);
    g.s.player(g.them).life()
}

#[test]
fn a_gain_of_three_triggers_once_for_three() {
    let (mut g, device) = game();
    activate(&mut g, device, 0);
    assert_eq!(waiting(&g), 1);
    assert_eq!(their_life(&mut g), 17);
}

#[test]
fn two_gains_trigger_twice() {
    let (mut g, device) = game();
    activate(&mut g, device, 1);
    // The two may wait to be ordered before either is on the stack.
    assert_eq!(waiting(&g), 2);
    assert_eq!(their_life(&mut g), 17);
}

#[test]
fn an_opponents_gain_does_not_trigger_you() {
    let (mut g, device) = game();
    activate(&mut g, device, 2);
    assert_eq!(g.s.player_counters_of(g.them, ENERGY), 2);
    assert_eq!(waiting(&g), 0);
}

#[test]
fn paying_energy_triggers_nothing() {
    let (mut g, device) = game();
    g.s.add_player_counters(g.me, ENERGY, 2).unwrap();
    activate(&mut g, device, 3);
    assert_eq!(g.s.player_counters_of(g.me, ENERGY), 0);
    assert_eq!(waiting(&g), 0);
    assert_eq!(their_life(&mut g), 20);
}

#[test]
fn proliferating_energy_triggers_for_one() {
    let (mut g, device) = game();
    g.s.add_player_counters(g.me, ENERGY, 2).unwrap();
    activate(&mut g, device, 4);
    let me = g.me;
    g.pick(Opt::Player(me));
    if g.current().kind == DecisionKind::ChooseUpTo {
        g.pick(Opt::Done);
    }
    assert_eq!(g.s.player_counters_of(me, ENERGY), 3);
    assert_eq!(waiting(&g), 1);
    assert_eq!(their_life(&mut g), 19);
}
