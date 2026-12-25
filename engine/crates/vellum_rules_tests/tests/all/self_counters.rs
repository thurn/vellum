//! Costs that remove counters from the ability's own source as it resolves, "you may remove two
//! oil counters from it" and "unless you remove two oil counters from it", and "destroy each
//! nonland permanent with mana value equal to the number of oil counters on" a sacrificed
//! source (see CR 118.3, CR 118.12a and CR 608.2h).
//!
//! Implements: none. Exercises payments that the casting modules make.

use vellum_card::definition::Shape;
use vellum_card::effect::build::{
    add_counters, destroy, gain_life, if_then, if_you_do, may_pay_cost, nonland, permanents,
    sequence, this, unless,
};
use vellum_card::{
    Ability, Amount, CardDef, Comparison, Cost, CostPart, CounterKind, Face, Filter, ManaCost,
    ObjectAbility, Objects, Players, Stat, StatValue, Types,
};

use super::LAND;
use super::cast::Game;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

const TWO_OIL: Cost = Cost::of(ManaCost::NONE, &[CostPart::remove_n(CounterKind::Oil, 2)]);

/// "{0}: Put an oil counter on this.", "{0}: You may remove two oil counters from it. If you
/// do, you gain 3 life.", "{0}: You gain 3 life unless you remove two oil counters from it."
/// and "{0}, Sacrifice this: Destroy each nonland permanent with mana value equal to the number
/// of oil counters on this."
static DEVICE: CardDef = CardDef {
    name: "Test Oil Device",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        cost: ManaCost::generic(5),
        abilities: &[
            Ability::activated(Cost::NONE).effect(&add_counters(this(), CounterKind::Oil, 1)),
            Ability::activated(Cost::NONE).effect(&sequence(&[
                may_pay_cost(Players::You, TWO_OIL),
                if_then(if_you_do(), &gain_life(Players::You, 3)),
            ])),
            Ability::activated(Cost::NONE).effect(&unless(
                &gain_life(Players::You, 3),
                Players::You,
                TWO_OIL,
            )),
            Ability::activated(Cost::of(ManaCost::NONE, &[CostPart::SACRIFICE])).effect(&destroy(
                permanents(Filter::All(&[
                    nonland(),
                    Filter::stat(
                        Stat::ManaValue,
                        Comparison::Equal,
                        StatValue::Amount(&Amount::Counters(Objects::This, CounterKind::Oil)),
                    ),
                ])),
            )),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static FREE: CardDef = CardDef {
    name: "Test Free Bear",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static ONE: CardDef = CardDef {
    name: "Test One Bear",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        cost: ManaCost::generic(1),
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[&LAND, &DEVICE, &FREE, &ONE]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (1, "Test Oil Device"),
    (2, "Test Free Bear"),
    (2, "Test One Bear"),
];

/// The device on the starting player's battlefield with `oil` oil counters.
fn board(oil: u8) -> (Game, Slot) {
    let mut game = Game::with(&CARDS, DECK, Profile::EXACT);
    let device = game.give(game.me, DEVICE.name, Zone::Battlefield);
    for _ in 0..oil {
        activate(&mut game, device, 0);
        game.pass_both();
    }
    (game, device)
}

fn activate(game: &mut Game, device: Slot, index: u8) {
    game.pick(Opt::Activate {
        slot: device,
        ability: ObjectAbility::own(index),
    });
}

fn oil(game: &Game, device: Slot) -> i64 {
    i64::from(game.s.counters_of(device, CounterKind::Oil))
}

fn life(game: &Game) -> i64 {
    i64::from(game.s.player(game.me).life())
}

#[test]
fn a_yes_removes_two_counters_and_a_no_removes_none() {
    for (answer, left, gained) in [(Opt::Yes, 1, 3), (Opt::No, 3, 0)] {
        let (mut game, device) = board(3);
        activate(&mut game, device, 1);
        game.pass_both();
        assert_eq!(game.current().kind, DecisionKind::YesNo);
        game.pick(answer);
        assert_eq!(oil(&game, device), left);
        assert_eq!(life(&game), 20 + gained);
    }
}

#[test]
fn unless_applies_only_when_the_counters_stay() {
    for (answer, left, gained) in [(Opt::Yes, 0, 0), (Opt::No, 2, 3)] {
        let (mut game, device) = board(2);
        activate(&mut game, device, 2);
        game.pass_both();
        game.pick(answer);
        assert_eq!(oil(&game, device), left);
        assert_eq!(life(&game), 20 + gained);
    }
}

/// One counter can't pay a cost of two, so nobody is asked (CR 118.3).
#[test]
fn too_few_counters_ask_nothing() {
    for (ability, gained) in [(1, 0), (2, 3)] {
        let (mut game, device) = board(1);
        activate(&mut game, device, ability);
        game.pass_both();
        assert_eq!(game.current().kind, DecisionKind::Priority);
        assert_eq!(oil(&game, device), 1);
        assert_eq!(life(&game), 20 + gained);
    }
}

/// The number of counters is read as the sacrificed source last had it (CR 608.2h).
#[test]
fn destroy_takes_the_mana_value_equal_to_the_last_known_counters() {
    let (mut game, device) = board(1);
    let free = game.give(game.them, FREE.name, Zone::Battlefield);
    let one = game.give(game.them, ONE.name, Zone::Battlefield);
    activate(&mut game, device, 3);
    game.pass_both();
    assert_eq!(game.s.object(one).zone(), Zone::Graveyard);
    assert_eq!(game.s.object(free).zone(), Zone::Battlefield);
}
