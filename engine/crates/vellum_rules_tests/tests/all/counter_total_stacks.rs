//! "That many" counters when one place holds a stack of identical tokens: each token's counters
//! count, and an effect on one permanent does nothing where it names several.

use vellum_card::definition::Shape;
use vellum_card::effect::build::{
    add_counters, create_tokens, permanents, remove_all_counters, sequence, you,
};
use vellum_card::{
    Ability, Amount, CardDef, CounterEffect, CounterKind, Effect, Face, Filter, ManaCost, Objects,
    Players, Types,
};

use crate::facade::{CardTable, Decklist};

use super::LAND;
use super::stacks::{
    WHITE_TOKEN_SOURCE, cast_the_spell, large_game_of, put_token_stack_on_battlefield,
    refresh_and_decide,
};

const CREATURES: Objects = permanents(Filter::Types(Types::CREATURE));

static TALLY: CardDef = CardDef {
    name: "Test Tally",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::SORCERY,
        cost: ManaCost::NONE,
        has_mana_cost: true,
        abilities: &[Ability::spell().effect(&sequence(&[
            add_counters(CREATURES, CounterKind::PlusOne, 1),
            Effect::GainLife {
                player: you(),
                amount: Amount::ThatMany,
            },
        ]))],
        ..Face::EMPTY
    }],
    tokens: &[],
};

static SWEEP: CardDef = CardDef {
    name: "Test Sweep",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::SORCERY,
        cost: ManaCost::NONE,
        has_mana_cost: true,
        abilities: &[Ability::spell().effect(&sequence(&[
            remove_all_counters(CREATURES),
            Effect::GainLife {
                player: you(),
                amount: Amount::ThatMany,
            },
        ]))],
        ..Face::EMPTY
    }],
    tokens: &[],
};

static TRIM: CardDef = CardDef {
    name: "Test Trim",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::SORCERY,
        cost: ManaCost::NONE,
        has_mana_cost: true,
        abilities: &[Ability::spell().effect(&sequence(&[
            Effect::Counters(CounterEffect::RemoveCounters {
                objects: CREATURES,
                kind: None,
                count: Amount::Fixed(1),
                up_to: false,
            }),
            Effect::GainLife {
                player: you(),
                amount: Amount::ThatMany,
            },
        ]))],
        ..Face::EMPTY
    }],
    tokens: &[],
};

static BARTER: CardDef = CardDef {
    name: "Test Barter",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::SORCERY,
        cost: ManaCost::NONE,
        has_mana_cost: true,
        abilities: &[Ability::spell().effect(&sequence(&[
            create_tokens(you(), &WHITE_TOKEN_SOURCE, 2),
            Effect::ExchangeLifeAndToughness {
                player: Players::You,
                object: Objects::Those,
            },
        ]))],
        ..Face::EMPTY
    }],
    tokens: &[&WHITE_TOKEN_SOURCE],
};

static CARDS: CardTable =
    CardTable::new(&[&LAND, &WHITE_TOKEN_SOURCE, &TALLY, &SWEEP, &TRIM, &BARTER]);

const DECK: &Decklist = &[
    (40, "Test Land"),
    (4, "Test White Token Source"),
    (4, "Test Tally"),
    (4, "Test Sweep"),
    (4, "Test Trim"),
    (4, "Test Barter"),
];

/// Casts `spell` beside a stack of three tokens that each hold `counters` +1/+1 counters, and
/// returns its caster's life total afterwards.
fn life_after(spell: &str, counters: u64) -> i64 {
    let (t, mut s) = large_game_of(&CARDS, DECK);
    let me = refresh_and_decide(&t, &mut s).player;
    let tokens = put_token_stack_on_battlefield(&t, &mut s, me, &WHITE_TOKEN_SOURCE, 3);
    s.board()
        .set_counters(tokens, CounterKind::PlusOne, counters)
        .unwrap();
    cast_the_spell(&t, &mut s, spell, tokens);
    s.player(me).life()
}

#[test]
fn counters_put_on_a_stack_count_for_each_token() {
    assert_eq!(life_after("Test Tally", 0), 23);
}

#[test]
fn counters_removed_from_a_stack_count_for_each_token() {
    assert_eq!(life_after("Test Sweep", 2), 26);
    assert_eq!(life_after("Test Trim", 2), 23);
}

/// Two tokens are two creatures, so there is no one toughness to exchange with.
#[test]
fn an_exchange_with_two_stacked_tokens_does_nothing() {
    assert_eq!(life_after("Test Barter", 0), 20);
}
