//! "If a creature you control would connive, instead you draw a card, then that creature
//! connives." ([`Replacement::draws_before_conniving`], CR 701.50), with test-only cards.

use vellum_card::Replacement;
use vellum_card::prelude::*;

use super::LAND;
use super::cast::Game;
use crate::facade::card::{AbilityIx, ObjectAbility};
use crate::facade::ids::{Seat, Slot};
use crate::facade::{CardTable, Choice, Decklist, Opt, Profile};

const YOURS: Filter = Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]);

const fn connive(count: u8) -> KeywordEffect {
    KeywordEffect::Connive {
        objects: Objects::This,
        count: Amount::Fixed(count),
    }
}

/// A 1/1 with "{0}: This creature connives.", "{0}: This creature connives 2.", "{0}: This creature
/// connives 0." and "Sacrifice this creature: It connives."
static SCHEMER: CardDef = card(
    "Test Schemer",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[
            Ability::activated(Cost::of_parts(&[])).effect(&Effect::Keyword(&const { connive(1) })),
            Ability::activated(Cost::of_parts(&[])).effect(&Effect::Keyword(&const { connive(2) })),
            Ability::activated(Cost::of_parts(&[])).effect(&Effect::Keyword(&const { connive(0) })),
            Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
                .effect(&Effect::Keyword(&const { connive(1) })),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static LEADER: CardDef = card(
    "Test Leader",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::replacing(&Replacement::draws_before_conniving(
            &YOURS, 1,
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Whenever a creature you control connives, you gain 1 life."
static WATCHER: CardDef = card(
    "Test Watcher",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[
            Ability::triggered(&Trigger::connives(vellum_card::Subject::A(YOURS)))
                .effect(&gain_life(you(), 1)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &SCHEMER, &LEADER, &WATCHER]);
const DECK: &Decklist = &[
    (50, "Test Land"),
    (4, "Test Schemer"),
    (4, "Test Leader"),
    (4, "Test Watcher"),
];

/// A game in which each player controls that many Test Leaders, and a Test Schemer of yours.
fn game(mine: usize, theirs: usize) -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    for _ in 0..mine {
        g.give(me, LEADER.name, Zone::Battlefield);
    }
    for _ in 0..theirs {
        g.give(them, LEADER.name, Zone::Battlefield);
    }
    let schemer = g.give(me, SCHEMER.name, Zone::Battlefield);
    (g, schemer)
}

/// Activates the ability at `index` and resolves it. Returns how many cards you and your opponent
/// drew, and how many you discarded.
fn activated(g: &mut Game, schemer: Slot, index: u8) -> (usize, usize, usize) {
    let (me, them) = (g.me, g.them);
    let library = |g: &Game, player: Seat| g.s.library(player).len();
    let graveyard = |g: &Game| {
        (g.s.graveyard(me).iter())
            .filter(|&&slot| slot != schemer)
            .count()
    };
    let before = (library(g, me), library(g, them), graveyard(g));
    g.pick(Opt::Activate {
        slot: schemer,
        ability: ObjectAbility::Own(AbilityIx::new(index)),
    });
    while !g.s.stack().is_empty() {
        g.choose(Choice(0));
    }
    (
        before.0 - library(g, me),
        before.1 - library(g, them),
        graveyard(g) - before.2,
    )
}

#[test]
fn its_controller_draws_a_card_first() {
    let (mut g, schemer) = game(1, 0);
    assert_eq!(activated(&mut g, schemer, 0), (2, 0, 1));
}

/// Each applies once ([CR 614.5]): "A replacement effect doesn’t invoke itself repeatedly; it gets
/// only one opportunity to affect an event or any modified events that may replace that event."
///
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
#[test]
fn two_of_them_draw_a_card_each() {
    let (mut g, schemer) = game(2, 0);
    assert_eq!(activated(&mut g, schemer, 0), (3, 0, 1));
}

#[test]
fn one_an_opponent_controls_does_nothing() {
    let (mut g, schemer) = game(0, 1);
    assert_eq!(activated(&mut g, schemer, 0), (1, 0, 1));
}

/// Conniving 2 is one event, so one more card is drawn and two are discarded.
#[test]
fn conniving_two_draws_one_more_card() {
    let (mut g, schemer) = game(1, 0);
    assert_eq!(activated(&mut g, schemer, 1), (3, 0, 2));
}

/// "If a permanent would connive 0, no connive event occurs" (see CR 701.50e).
#[test]
fn conniving_zero_is_no_event_to_replace() {
    let (mut g, schemer) = game(1, 0);
    assert_eq!(activated(&mut g, schemer, 2), (0, 0, 0));
}

/// A creature that has left still connives (see CR 701.50b), as one that you controlled.
#[test]
fn a_creature_that_has_left_connives_for_its_last_controller() {
    let (mut g, schemer) = game(1, 0);
    assert_eq!(activated(&mut g, schemer, 3), (2, 0, 1));
}

/// How much life you and your opponent gain by "whenever a creature you control connives" when the
/// Test Schemer's ability at `index` resolves, with `mine` and `theirs` of the enchantment.
fn life_gained(mine: usize, theirs: usize, index: u8) -> (i32, i32) {
    let (mut g, schemer) = game(0, 0);
    let (me, them) = (g.me, g.them);
    for _ in 0..mine {
        g.give(me, WATCHER.name, Zone::Battlefield);
    }
    for _ in 0..theirs {
        g.give(them, WATCHER.name, Zone::Battlefield);
    }
    let life = |g: &Game| {
        (
            i32::from(g.s.player(me).life()),
            i32::from(g.s.player(them).life()),
        )
    };
    let before = life(&g);
    activated(&mut g, schemer, index);
    let after = life(&g);
    (after.0 - before.0, after.1 - before.1)
}

/// Each ability of the creature's controller triggers once, and none of the opponent's.
#[test]
fn only_its_controllers_abilities_trigger() {
    assert_eq!(life_gained(2, 1, 0), (2, 0));
}

/// "Connives 2" is one event, however many cards it draws (see CR 701.50d).
#[test]
fn conniving_two_triggers_once() {
    assert_eq!(life_gained(1, 0, 1), (1, 0));
}

/// "If a permanent would connive 0, no connive event occurs" (see CR 701.50e).
#[test]
fn conniving_zero_triggers_nothing() {
    assert_eq!(life_gained(1, 0, 2), (0, 0));
}

/// The creature was sacrificed for the cost, and connived as you last controlled it.
#[test]
fn a_creature_that_has_left_triggers_too() {
    assert_eq!(life_gained(1, 1, 3), (1, 0));
}
