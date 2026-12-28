//! What a resolution destroyed or exiled that a filter matched, where one permanent of the state is
//! a stack of several tokens: each token counts, and so does its power.
//!
//! Implements: none. Exercises CR 608.2h.

use vellum_card::effect::build::{destroy, exile, permanents, sequence};
use vellum_card::prelude::*;

use super::LAND;
use super::stacks::{large_game_of, put_token_stack_on_battlefield, refresh_and_decide};
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Replay, Scratch, apply};

static GOBLIN: CardDef = card(
    "Test Goblin",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .subtypes(Subtypes::of(&[Subtype::Goblin]))
        .power_toughness(2, 1)],
);

const YOURS: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Token,
    Filter::Whose(&Players::You),
]);
const CREATURES: Objects = permanents(Filter::Types(Types::CREATURE));

const fn sorcery(abilities: &'static [Ability]) -> Face {
    Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(abilities)
}

/// "Destroy all creatures. You gain life equal to the number of creature tokens you controlled
/// that were destroyed this way."
static SWEEP: CardDef = card(
    "Test Sweep",
    &[sorcery(&[Ability::spell().effect(&sequence(&[
        destroy(CREATURES),
        Effect::GainLife {
            player: Players::You,
            amount: Amount::DestroyedMatching(&YOURS),
        },
    ]))])],
);

/// "Exile all creatures. You gain life equal to the total power of creature tokens you
/// controlled that were exiled this way."
static PURGE: CardDef = card(
    "Test Purge",
    &[sorcery(&[Ability::spell().effect(&sequence(&[
        exile(CREATURES),
        Effect::GainLife {
            player: Players::You,
            amount: Amount::PowerExiledMatching(&YOURS),
        },
    ]))])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &GOBLIN, &SWEEP, &PURGE]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (4, "Test Goblin"),
    (4, "Test Sweep"),
    (4, "Test Purge"),
];

/// The life I gain from `spell` with a stack of five of my 2/1 tokens and one of three of the
/// other player's on the battlefield.
fn life_gained(spell: &str) -> i64 {
    let (t, mut s) = large_game_of(&CARDS, DECK);
    let me = refresh_and_decide(&t, &mut s).player;
    let them = (s.opponents_of(me).in_seat_order().next()).expect("an opponent");
    put_token_stack_on_battlefield(&t, &mut s, me, &GOBLIN, 5);
    put_token_stack_on_battlefield(&t, &mut s, them, &GOBLIN, 3);
    let card = *(s.library(me).iter())
        .find(|&&slot| s.definition_name(&t, slot) == spell)
        .expect("one in the library");
    let top = vellum_kernel::zone::Place::Top;
    s.move_object(&mut Sink::off(), card, Zone::Hand, top)
        .unwrap();
    let before = s.player(me).life();
    let (mut x, mut cast) = (Scratch::new(), false);
    loop {
        let d = refresh_and_decide(&t, &mut s);
        if cast && d.kind == DecisionKind::Priority && s.stack().is_empty() {
            break;
        }
        let options = || (0..d.len()).filter_map(|i| d.candidates.option(Choice::at(i)));
        let at = (options())
            .position(|opt| matches!(opt, Opt::Cast { slot, .. } if !cast && slot == card))
            .or_else(|| options().position(|opt| matches!(opt, Opt::Pass)))
            .unwrap_or(0);
        cast |= matches!(options().nth(at), Some(Opt::Cast { .. }));
        apply(&mut s, &t, &mut x, &mut Replay, Choice::at(at));
    }
    s.player(me).life() - before
}

#[test]
fn each_destroyed_token_of_a_stack_counts() {
    assert_eq!(life_gained("Test Sweep"), 5);
}

#[test]
fn each_exiled_token_of_a_stack_adds_its_power() {
    assert_eq!(life_gained("Test Purge"), 10);
}
