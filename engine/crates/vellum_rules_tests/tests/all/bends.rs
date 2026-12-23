//! The acts of bending (CR 701.66b, CR 701.67c) and the set of them kept for the turn.
//!
//! A watcher gains its controller 1 life for each act of bending, and an asker's spell gains
//! 100 life if its caster has bent all four ways this turn. No rule raises an airbend yet, and
//! firebending needs a combat, so these tests note those two in the store themselves.

use vellum_card::effect::build::{earthbend, gain_life, if_then, target, you};
use vellum_card::phrases::earthbend_target;
use vellum_card::{
    Ability, Act, Acts, Amount, CardDef, Condition, Cost, CostPart, Face, ManaCost, ObjectAbility,
    Players, Span, Trigger, Types,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::state::{Count, Zone};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

const fn card(name: &'static str, face: &'static Face) -> CardDef {
    vellum_card::prelude::card(name, std::slice::from_ref(face))
}

const fn free(types: Types, abilities: &'static [Ability]) -> Face {
    Face::EMPTY
        .cost(ManaCost::NONE)
        .types(types)
        .abilities(abilities)
}

/// "Whenever you waterbend, earthbend, firebend, or airbend, you gain 1 life."
static WATCHER: CardDef = card(
    "Test Watcher",
    &free(
        Types::ENCHANTMENT,
        &[
            Ability::triggered(&Trigger::player_acts(Players::You, Acts::BENDS))
                .effect(&gain_life(you(), 1)),
        ],
    ),
);
/// "If you've done all four this turn, you gain 100 life."
static ASKER: CardDef = card(
    "Test Asker",
    &free(
        Types::SORCERY,
        &[Ability::spell().effect(&if_then(Condition::BentAll(you()), &gain_life(you(), 100)))],
    ),
);
static EARTHBEND: CardDef = card(
    "Test Earthbend",
    &free(
        Types::SORCERY,
        &[Ability::spell()
            .target(&earthbend_target())
            .effect(&earthbend(target(), Amount::Fixed(1)))],
    ),
);
/// "Waterbend {1}: You gain 10 life."
static WATERBEND: CardDef = card(
    "Test Waterbend",
    &free(
        Types::ENCHANTMENT,
        &[
            Ability::activated(Cost::of(ManaCost::generic(1), &[CostPart::waterbend(1)]))
                .effect(&gain_life(you(), 10)),
        ],
    ),
);

static WATCHED: CardTable = CardTable::new(&[&LAND, &WATCHER, &ASKER, &EARTHBEND, &WATERBEND]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (1, "Test Watcher"),
    (3, "Test Asker"),
    (3, "Test Earthbend"),
    (1, "Test Waterbend"),
];
/// The same with no card that triggers on an act.
const UNWATCHED: &Decklist = &[
    (30, "Test Land"),
    (3, "Test Asker"),
    (3, "Test Earthbend"),
    (1, "Test Waterbend"),
];

fn life(g: &Game) -> i64 {
    vellum_kernel::Number::to_i64(g.s.player(g.me).life())
}

fn bends(g: &Game) -> u8 {
    g.s.counted(&g.t, Count::Bends, Span::ThisTurn, g.me)
}

fn note(g: &mut Game, act: Act) {
    let me = g.me;
    g.s.count_by(&g.t, Count::Bends, me, act.bend_bit().unwrap())
        .unwrap();
}

/// Passes until the stack is empty, with the first answer to every question.
fn settle(g: &mut Game) {
    while !g.s.stack().is_empty() || !g.s.triggers().is_empty() {
        if g.current().kind == DecisionKind::Priority {
            g.pass_both();
        } else {
            g.choose(Choice(0));
        }
    }
}

fn casts(g: &mut Game, name: &str) {
    let spell = g.give(g.me, name, Zone::Hand);
    g.pick(cast(spell));
    settle(g);
}

fn waterbends(g: &mut Game) {
    let source = g.give(g.me, WATERBEND.name, Zone::Battlefield);
    g.give(g.me, LAND.name, Zone::Battlefield);
    g.pick(Opt::Activate {
        slot: source,
        ability: ObjectAbility::own(0),
    });
    settle(g);
}

#[test]
fn each_act_triggers_once_and_is_noted_once_a_turn() {
    let mut g = Game::with(&WATCHED, DECK, Profile::EXACT);
    g.give(g.me, WATCHER.name, Zone::Battlefield);
    g.give(g.me, LAND.name, Zone::Battlefield);
    casts(&mut g, EARTHBEND.name);
    assert_eq!(life(&g), 21);
    assert_eq!(bends(&g), Act::Earthbends.bend_bit().unwrap());
    casts(&mut g, EARTHBEND.name);
    assert_eq!(life(&g), 22);
    assert_eq!(bends(&g), Act::Earthbends.bend_bit().unwrap());
    // The waterbend trigger's 1 and the ability's own 10.
    waterbends(&mut g);
    assert_eq!(life(&g), 33);
}

#[test]
fn only_all_four_ways_answer_done_all_four_with_or_without_a_trigger() {
    for deck in [DECK, UNWATCHED] {
        let mut g = Game::with(&WATCHED, deck, Profile::EXACT);
        g.give(g.me, LAND.name, Zone::Battlefield);
        casts(&mut g, EARTHBEND.name);
        waterbends(&mut g);
        casts(&mut g, ASKER.name);
        assert_eq!(life(&g), 30);
        note(&mut g, Act::Firebends);
        casts(&mut g, ASKER.name);
        assert_eq!(life(&g), 30);
        note(&mut g, Act::Airbends);
        assert_eq!(bends(&g), Act::ALL_BENDS);
        casts(&mut g, ASKER.name);
        assert_eq!(life(&g), 130);
    }
}
