//! "Whenever you put one or more counters on a permanent or player"
//! (`TriggerEvent::CountersPutAnywhere`): once for each permanent and each player given counters
//! at one time, of however many kinds and from however many sources (CR 603.2c), for the number
//! put. And "if you would proliferate, proliferate twice instead" (`Replaced::Proliferate`), two
//! of which make four.
//!
//! The listeners make each opponent lose life, so the triggers waiting say how often each
//! triggered and the opponent's life total for how much.

use vellum_card::definition::Shape;
use vellum_card::effect::build::{
    add_counters, add_player_counters, creature, damage_from, may_put_each_kind_or,
    move_any_number_of_chosen_counters, permanents, put_chosen_kind_on_others, sequence, yours,
};
use vellum_card::{
    Ability, Amount, CardDef, Cost, CounterKind, Effect, Face, Filter, Keywords, ObjectAbility,
    Objects, Players, Recipients, Replacement, Trigger, Types,
};

use super::events::resolve_all;
use super::{LAND, cast::Game};
use crate::facade::decision::DecisionKind;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Opt, Profile};

const EACH_LOSES_THAT_MUCH: Effect = Effect::LoseLife {
    player: Players::EachOpponent,
    amount: Amount::Carried,
};

/// "Whenever you put one or more counters on a permanent or player, each opponent loses that much
/// life."
static ANYWHERE: CardDef = CardDef {
    name: "Test Counters Listener",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[
            Ability::triggered(&const { Trigger::counters_put_anywhere(Players::You) })
                .effect(&EACH_LOSES_THAT_MUCH),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "If you would proliferate, proliferate twice instead. Whenever you proliferate, each opponent
/// loses 1 life."
static DOUBLER: CardDef = CardDef {
    name: "Test Proliferate Doubler",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[
            Ability::replacing(&Replacement::multiplies_proliferating(Players::You, 2)),
            Ability::triggered(&const { Trigger::proliferates(Players::You) }).effect(
                &Effect::LoseLife {
                    player: Players::EachOpponent,
                    amount: Amount::Fixed(1),
                },
            ),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// Its abilities proliferate, have each creature you control deal 1 damage to each opponent,
/// give each opponent two poison counters, and have your creatures deal 1 damage to theirs.
static DEVICE: CardDef = CardDef {
    name: "Test Counters Source",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::activated(Cost::NONE).effect(&Effect::Proliferate),
            Ability::activated(Cost::NONE).effect(&damage_from(
                permanents(Filter::All(&[creature(), yours()])),
                &Recipients::Players(Players::EachOpponent),
                Amount::Fixed(1),
            )),
            Ability::activated(Cost::NONE).effect(&add_player_counters(
                Players::EachOpponent,
                CounterKind::Poison,
                2,
            )),
            Ability::activated(Cost::NONE).effect(&damage_from(
                permanents(Filter::All(&[creature(), yours()])),
                &Recipients::Permanents(permanents(Filter::All(&[
                    creature(),
                    Filter::Whose(&Players::EachOpponent),
                ]))),
                Amount::Fixed(1),
            )),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static INFECTOR: CardDef = CardDef {
    name: "Test Infector",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        keywords: Keywords::INFECT,
        power: Some(1),
        toughness: Some(1),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static WALL: CardDef = CardDef {
    name: "Test Wall",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(0),
        toughness: Some(5),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

const CREATURES: Objects = permanents(Filter::All(&[creature(), yours()]));
const ARTIFACTS: Objects = permanents(Filter::Types(Types::ARTIFACT));
const PLANESWALKERS: Objects = permanents(Filter::Types(Types::PLANESWALKER));

/// Its abilities move any number of counters from your creatures onto your artifacts, then
/// onto a planeswalker, substitute +1/+1 counters for each kind your creatures have, and put a
/// shield counter on each of your creatures before spreading a chosen kind.
static CHOOSER: CardDef = CardDef {
    name: "Test Counter Chooser",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::activated(Cost::NONE)
                .effect(&move_any_number_of_chosen_counters(CREATURES, ARTIFACTS)),
            Ability::activated(Cost::NONE).effect(&move_any_number_of_chosen_counters(
                CREATURES,
                PLANESWALKERS,
            )),
            Ability::activated(Cost::NONE).effect(&may_put_each_kind_or(
                CREATURES,
                ARTIFACTS,
                CounterKind::PlusOne,
            )),
            Ability::activated(Cost::NONE).effect(&sequence(&[
                add_counters(CREATURES, CounterKind::Shield, 1),
                put_chosen_kind_on_others(CREATURES, CREATURES),
            ])),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[
    &LAND, &ANYWHERE, &DOUBLER, &DEVICE, &INFECTOR, &WALL, &CHOOSER,
]);
const DECK: &Decklist = &[
    (40, "Test Land"),
    (2, "Test Counters Listener"),
    (2, "Test Proliferate Doubler"),
    (2, "Test Counters Source"),
    (2, "Test Infector"),
    (2, "Test Wall"),
    (1, "Test Counter Chooser"),
];

fn game(with: &[&str]) -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for name in with {
        g.give(g.me, name, Zone::Battlefield);
    }
    let device = g.give(g.me, DEVICE.name, Zone::Battlefield);
    (g, device)
}

/// Activates the source's ability `index` and passes until it resolves or asks.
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
fn two_kinds_on_a_player_at_once_trigger_once_for_two() {
    let (mut g, device) = game(&[ANYWHERE.name]);
    let them = g.them;
    for kind in [CounterKind::Poison, CounterKind::Energy] {
        g.s.add_player_counters(them, kind, 1).unwrap();
    }
    activate(&mut g, device, 0);
    g.pick(Opt::Player(them));
    assert_eq!(g.s.player_counters_of(them, CounterKind::Energy), 2);
    assert_eq!(waiting(&g), 1);
    assert_eq!(their_life(&mut g), 18);
}

#[test]
fn two_kinds_on_a_permanent_at_once_trigger_once_for_two() {
    let (mut g, device) = game(&[ANYWHERE.name]);
    for kind in [CounterKind::Oil, CounterKind::Charge] {
        g.s.board().set_counters(device, kind, 1).unwrap();
    }
    activate(&mut g, device, 0);
    g.pick(Opt::Object(device));
    assert_eq!(waiting(&g), 1);
    assert_eq!(their_life(&mut g), 18);
}

#[test]
fn a_permanent_and_a_player_trigger_once_each() {
    let (mut g, device) = game(&[ANYWHERE.name]);
    let me = g.me;
    g.s.board()
        .set_counters(device, CounterKind::Oil, 1)
        .unwrap();
    g.s.add_player_counters(me, CounterKind::Energy, 1).unwrap();
    activate(&mut g, device, 0);
    g.pick(Opt::Player(me));
    g.pick(Opt::Object(device));
    assert_eq!(waiting(&g), 2);
    assert_eq!(their_life(&mut g), 18);
}

#[test]
fn the_poison_of_two_sources_at_once_triggers_once() {
    let (mut g, device) = game(&[ANYWHERE.name, INFECTOR.name, INFECTOR.name]);
    activate(&mut g, device, 1);
    let them = g.them;
    assert_eq!(g.s.player_counters_of(them, CounterKind::Poison), 2);
    assert_eq!(waiting(&g), 1);
    assert_eq!(their_life(&mut g), 18);
}

#[test]
fn the_wither_of_two_sources_at_once_triggers_once() {
    let (mut g, device) = game(&[ANYWHERE.name, INFECTOR.name, INFECTOR.name]);
    let wall = g.give(g.them, WALL.name, Zone::Battlefield);
    activate(&mut g, device, 3);
    assert_eq!(g.s.counters_of(wall, CounterKind::MinusOne), 2);
    assert_eq!(waiting(&g), 1);
    assert_eq!(their_life(&mut g), 18);
}

#[test]
fn counters_an_opponent_gets_are_put_by_the_ability_s_controller() {
    let (mut g, device) = game(&[ANYWHERE.name]);
    activate(&mut g, device, 2);
    assert_eq!(waiting(&g), 1);
    assert_eq!(their_life(&mut g), 18);
}

#[test]
fn two_replacements_proliferate_four_times() {
    let (mut g, device) = game(&[DOUBLER.name, DOUBLER.name]);
    g.s.board()
        .set_counters(device, CounterKind::Oil, 1)
        .unwrap();
    activate(&mut g, device, 0);
    for _ in 0..4 {
        assert_eq!(g.current().kind, DecisionKind::ChooseUpTo);
        g.pick(Opt::Object(device));
    }
    assert_eq!(g.s.counters_of(device, CounterKind::Oil), 5);
    // Each of the two triggers for each of the four.
    assert_eq!(waiting(&g), 8);
    assert_eq!(their_life(&mut g), 12);
}

/// A game with the chooser, the listener and a wall that has two +1/+1 counters and a flying
/// counter.
fn chooser() -> (Game, Slot, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.me, ANYWHERE.name, Zone::Battlefield);
    let chooser = g.give(g.me, CHOOSER.name, Zone::Battlefield);
    let wall = g.give(g.me, WALL.name, Zone::Battlefield);
    let mut board = g.s.board();
    board.set_counters(wall, CounterKind::PlusOne, 2).unwrap();
    board.set_counters(wall, CounterKind::Flying, 1).unwrap();
    (g, chooser, wall)
}

fn number(kind: CounterKind) -> Opt {
    Opt::Number(kind as u32)
}

#[test]
fn chosen_counters_of_two_kinds_move_together() {
    let (mut g, chooser, wall) = chooser();
    activate(&mut g, chooser, 0);
    g.pick(Opt::Object(wall));
    g.pick(number(CounterKind::PlusOne));
    g.pick(Opt::Object(wall));
    g.pick(number(CounterKind::Flying));
    g.pick(Opt::Done);
    assert_eq!(g.s.counters_of(chooser, CounterKind::PlusOne), 1);
    assert_eq!(g.s.counters_of(chooser, CounterKind::Flying), 1);
    assert_eq!(g.s.counters_of(wall, CounterKind::PlusOne), 1);
    assert_eq!(g.s.counters_of(wall, CounterKind::Flying), 0);
    // One time of two counters.
    assert_eq!(waiting(&g), 1);
    assert_eq!(their_life(&mut g), 18);
}

#[test]
fn no_counter_leaves_for_a_destination_that_is_not_there() {
    let (mut g, chooser, wall) = chooser();
    activate(&mut g, chooser, 1);
    assert_eq!(g.s.counters_of(wall, CounterKind::PlusOne), 2);
    assert_eq!(g.s.counters_of(wall, CounterKind::Flying), 1);
    assert_eq!(waiting(&g), 0);
}

#[test]
fn each_kind_is_offered_once_and_may_be_declined() {
    let (mut g, chooser, _) = chooser();
    activate(&mut g, chooser, 2);
    // One question for the two +1/+1 counters, then one for the flying counter.
    g.pick(number(CounterKind::PlusOne));
    g.pick(Opt::Done);
    assert_eq!(g.s.counters_of(chooser, CounterKind::PlusOne), 1);
    assert_eq!(g.s.counters_of(chooser, CounterKind::Flying), 0);
}

#[test]
fn a_counter_put_earlier_in_the_instruction_can_be_the_one_spread() {
    let (mut g, chooser, wall) = chooser();
    let other = g.give(g.me, WALL.name, Zone::Battlefield);
    activate(&mut g, chooser, 3);
    g.pick(Opt::Object(wall));
    g.pick(number(CounterKind::Shield));
    assert_eq!(g.s.counters_of(wall, CounterKind::Shield), 1);
    assert_eq!(g.s.counters_of(other, CounterKind::Shield), 2);
}
