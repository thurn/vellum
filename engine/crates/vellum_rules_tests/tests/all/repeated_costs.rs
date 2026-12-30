//! "As an additional cost to cast this spell, you may pay [cost] any number of times", with no
//! keyword (see CR 601.2b, see CR 601.2f): each number is announced before the targets, the payments
//! say how many targets there are, a copy has the same numbers, and the spell is not kicked.

use vellum_card::definition::Shape;
use vellum_card::effect::build::{destroy, sequence, target, you};
use vellum_card::{
    Ability, Amount, CardDef, CastingOption, Effect, Face, Filter, PaidAmount, TargetKind,
    TargetSpec, Types, mana,
};

use super::cast::{Game, cast, index_of, object_index};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};
use vellum_card::Purpose;

/// Taste of Paradise's words.
static TASTE: CardDef = CardDef {
    name: "Test Taste",
    shape: Shape::Single,
    tokens: &[],
    faces: &[Face {
        cost: mana("{1}{G}"),
        types: Types::SORCERY,
        casting: &[CastingOption::Repeated(mana("{1}{G}"))],
        abilities: &[Ability::spell().effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Plus(
                3,
                &Amount::Times(3, &Amount::Paid(PaidAmount::TimesPaid(0))),
            ),
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

/// Primitive Justice's words.
static JUSTICE: CardDef = CardDef {
    name: "Test Justice",
    shape: Shape::Single,
    tokens: &[],
    faces: &[Face {
        cost: mana("{1}{R}"),
        types: Types::SORCERY,
        casting: &[
            CastingOption::Repeated(mana("{1}{R}")),
            CastingOption::Repeated(mana("{1}{G}")),
        ],
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::one_and_one_for_each_payment(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            )])
            .effect(&sequence(&[
                destroy(target()),
                Effect::GainLife {
                    player: you(),
                    amount: Amount::Paid(PaidAmount::TimesPaid(1)),
                },
            ]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

/// "Copy target spell."
static TWIN: CardDef = CardDef {
    name: "Test Twin",
    shape: Shape::Single,
    tokens: &[],
    faces: &[Face {
        cost: mana("{G}"),
        types: Types::INSTANT,
        abilities: &[Ability::spell().targeting(&[TargetSpec::spell()]).effect(
            &vellum_card::effect::build::copy_spell_keeping_targets(target()),
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

const fn relic(name: &'static str) -> CardDef {
    CardDef {
        name,
        shape: Shape::Single,
        tokens: &[],
        faces: &[Face {
            types: Types::ARTIFACT,
            has_mana_cost: true,
            ..Face::EMPTY
        }],
    }
}

static CUP: CardDef = relic("Test Cup");
static BOWL: CardDef = relic("Test Bowl");
static DISH: CardDef = relic("Test Dish");

const fn land(abilities: &'static [Ability]) -> [Face; 1] {
    [Face {
        types: Types::LAND,
        abilities,
        ..Face::EMPTY
    }]
}

static FOREST: CardDef = CardDef {
    name: "Test Forest",
    shape: Shape::Single,
    tokens: &[],
    faces: &land(&[Ability::tap_for_mana(crate::facade::card::ManaSet::one(
        crate::facade::card::ManaColor::Green,
    ))]),
};

static MOUNTAIN: CardDef = CardDef {
    name: "Test Mountain",
    shape: Shape::Single,
    tokens: &[],
    faces: &land(&[Ability::tap_for_mana(crate::facade::card::ManaSet::one(
        crate::facade::card::ManaColor::Red,
    ))]),
};

static CARDS: CardTable = CardTable::new(&[
    &TASTE, &JUSTICE, &TWIN, &CUP, &BOWL, &DISH, &FOREST, &MOUNTAIN,
]);

const DECK: &Decklist = &[
    (16, "Test Forest"),
    (16, "Test Mountain"),
    (4, "Test Taste"),
    (4, "Test Justice"),
    (4, "Test Twin"),
    (4, "Test Cup"),
    (4, "Test Bowl"),
    (4, "Test Dish"),
];

fn game(forests: usize, mountains: usize) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for (count, name) in [(forests, FOREST.name), (mountains, MOUNTAIN.name)] {
        for _ in 0..count {
            g.give(g.me, name, Zone::Battlefield);
        }
    }
    g
}

/// The numbers offered for a cost, whose question names the cost.
fn numbers(g: &mut Game, cost: &str) -> Vec<u8> {
    let d = g.decide();
    assert_eq!(d.kind, DecisionKind::Mode, "{d:?}");
    assert_eq!(d.prompt.purpose, Purpose::RepeatedCost);
    assert_eq!(d.prompt.cost, mana(cost), "{d:?}");
    (0..d.len())
        .filter_map(|i| match d.candidates.option(Choice::at(i)) {
            Some(Opt::Number(n)) => Some(n),
            _ => None,
        })
        .collect()
}

fn tapped(g: &Game) -> usize {
    (g.s.battlefield().iter())
        .filter(|&&slot| g.s.object(slot).is_tapped())
        .count()
}

fn choose_permanent(g: &mut Game, slot: Slot) {
    let d = g.decide();
    let choice = index_of(&d, Opt::Object(slot))
        .or_else(|| object_index(&d, slot))
        .unwrap_or_else(|| panic!("{slot} not offered in {d:?}"));
    g.choose(choice);
}

fn leaves(g: &mut Game, slot: Slot) {
    g.s.move_object(&mut Sink::off(), slot, Zone::Graveyard, Place::Top)
        .unwrap();
}

fn cast_card(g: &mut Game, name: &str) {
    let card = g.give(g.me, name, Zone::Hand);
    g.pick(cast(card));
}

fn life(g: &Game) -> i64 {
    vellum_kernel::Number::to_i64(g.s.player(g.me).life())
}

#[test]
fn the_number_is_announced_and_paid_for() {
    let mut g = game(7, 0);
    cast_card(&mut g, TASTE.name);
    // {1}{G} and two more of {1}{G} are six of the seven mana.
    assert_eq!(numbers(&mut g, "{1}{G}"), [0, 1, 2]);
    g.pick(Opt::Number(2));
    assert_eq!(tapped(&g), 6);
    let spell = g.s.stack().last().unwrap().object().unwrap().slot;
    assert!(!g.s.is_kicked_spell(&g.t, spell), "it is no kicker");
    g.pass_both();
    assert_eq!(life(&g), 29);
}

#[test]
fn nothing_is_asked_that_cant_be_paid_once() {
    let mut g = game(3, 0);
    cast_card(&mut g, TASTE.name);
    assert_eq!(g.decide().kind, DecisionKind::Priority);
    g.pass_both();
    assert_eq!(life(&g), 23);
}

#[test]
fn a_copy_has_the_same_number() {
    let mut g = game(7, 0);
    cast_card(&mut g, TASTE.name);
    g.pick(Opt::Number(2));
    let taste = g.s.stack().last().unwrap().object().unwrap();
    cast_card(&mut g, TWIN.name);
    if g.current().kind == DecisionKind::Target {
        g.pick_object(taste.slot);
    }
    for _ in 0..3 {
        g.pass_both();
    }
    assert_eq!(life(&g), 38);
}

#[test]
fn both_numbers_share_the_mana_and_the_targets() {
    let mut g = game(4, 4);
    let cup = g.give(g.them, CUP.name, Zone::Battlefield);
    let bowl = g.give(g.them, BOWL.name, Zone::Battlefield);
    let dish = g.give(g.them, DISH.name, Zone::Battlefield);
    cast_card(&mut g, JUSTICE.name);
    // Three artifacts are one target and two more, though there is mana for three more.
    assert_eq!(numbers(&mut g, "{1}{R}"), [0, 1, 2]);
    g.pick(Opt::Number(1));
    assert_eq!(numbers(&mut g, "{1}{G}"), [0, 1]);
    g.pick(Opt::Number(1));
    for slot in [cup, bowl, dish] {
        if g.current().kind == DecisionKind::Target {
            choose_permanent(&mut g, slot);
        }
    }
    assert_eq!(tapped(&g), 6);
    // The life is for the payment, though its target has become illegal.
    leaves(&mut g, dish);
    g.pass_both();
    for slot in [cup, bowl] {
        assert_eq!(g.s.object(slot).zone(), Zone::Graveyard);
    }
    assert_eq!(life(&g), 21);
}

#[test]
fn only_the_green_payments_gain_life() {
    let mut g = game(2, 4);
    g.give(g.them, CUP.name, Zone::Battlefield);
    g.give(g.them, BOWL.name, Zone::Battlefield);
    cast_card(&mut g, JUSTICE.name);
    g.pick(Opt::Number(1));
    // Both artifacts are targets, so the other cost can't be paid even once.
    while g.current().kind == DecisionKind::Target {
        g.choose(Choice::at(0));
    }
    assert_eq!(tapped(&g), 4);
    g.pass_both();
    assert_eq!(life(&g), 20);
}

#[test]
fn a_single_artifact_leaves_nothing_to_ask() {
    let mut g = game(4, 4);
    let cup = g.give(g.them, CUP.name, Zone::Battlefield);
    cast_card(&mut g, JUSTICE.name);
    assert_ne!(g.decide().kind, DecisionKind::Mode);
    leaves(&mut g, cup);
    g.pass_both();
    assert_eq!(life(&g), 20, "with every target illegal it does nothing");
}

#[test]
fn declining_the_first_cost_still_asks_for_the_second() {
    let mut g = game(3, 3);
    let cup = g.give(g.them, CUP.name, Zone::Battlefield);
    let bowl = g.give(g.them, BOWL.name, Zone::Battlefield);
    cast_card(&mut g, JUSTICE.name);
    assert_eq!(numbers(&mut g, "{1}{R}"), [0, 1]);
    g.pick(Opt::Number(0));
    assert_eq!(numbers(&mut g, "{1}{G}"), [0, 1]);
    g.pick(Opt::Number(1));
    // The other artifact is then the only one left for the second target.
    choose_permanent(&mut g, cup);
    assert_eq!(tapped(&g), 4);
    g.pass_both();
    for slot in [cup, bowl] {
        assert_eq!(g.s.object(slot).zone(), Zone::Graveyard);
    }
    assert_eq!(life(&g), 21);
}
