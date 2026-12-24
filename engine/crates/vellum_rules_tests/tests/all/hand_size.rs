//! Maximum hand sizes at cleanup (see CR 514.1), including copies of one static ability.

use super::{LAND, cast::Game};
use crate::facade::continuous::{layers, rule_change::maximum_hand};
use crate::facade::{CardTable, Choice, Profile, TurnStep, state::Zone};
use vellum_card::prelude::{
    Ability, CardDef, Face, Governed, HandSize, PlayerRules, Players, RuleChange, Types, When, card,
};

static REDUCTION: CardDef = card(
    "Reduce by four",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MaximumHandSize(HandSize::Plus(-4)),
            when: When::AsUsual,
        })])],
);
static SET: CardDef = card(
    "Set to five",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MaximumHandSize(HandSize::Set(5)),
            when: When::AsUsual,
        })])],
);
static INCREASE: CardDef = card(
    "Increase by two",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MaximumHandSize(HandSize::Plus(2)),
            when: When::AsUsual,
        })])],
);
static UNLIMITED: CardDef = card(
    "Unlimited hand",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
            when: When::AsUsual,
        })])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &REDUCTION, &SET, &INCREASE, &UNLIMITED]);

fn game(board: &[&CardDef]) -> Game {
    let mut g = Game::with(
        &CARDS,
        &[
            (16, LAND.name),
            (2, REDUCTION.name),
            (1, SET.name),
            (1, INCREASE.name),
            (1, UNLIMITED.name),
        ],
        Profile::EXACT,
    );
    for permanent in board {
        g.give(g.me, permanent.name, Zone::Battlefield);
    }
    layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    assert_eq!(maximum_hand(&g.s, &g.t, g.them), 7);
    g
}

#[test]
fn a_set_overrides_only_earlier_adjustments() {
    for (board, expected) in [
        ([&SET, &REDUCTION, &INCREASE], 3),
        ([&REDUCTION, &SET, &INCREASE], 7),
        ([&INCREASE, &REDUCTION, &SET], 5),
    ] {
        let g = game(&board);
        assert_eq!(maximum_hand(&g.s, &g.t, g.me), expected);
    }
}

fn cleanup(board: &[&CardDef], hand: u32, expected: u32) {
    let mut g = game(board);
    for _ in 0..hand {
        g.give(g.me, LAND.name, Zone::Hand);
    }
    g.at(g.me, TurnStep::End);
    // The next player can play a land, so the engine stops in their main phase.
    g.give(g.them, LAND.name, Zone::Hand);
    while g.decide().player == g.me {
        g.choose(Choice(0));
    }
    assert_eq!(g.s.turn().active(), g.them);
    assert_eq!(g.s.hand_size(g.me), expected);
}

#[test]
fn cleanup_counts_each_copy_and_never_discards_below_zero() {
    cleanup(&[&REDUCTION], 4, 3);
    cleanup(&[&REDUCTION], 5, 3);
    cleanup(&[&REDUCTION, &REDUCTION], 5, 0);
}

#[test]
fn no_maximum_overrides_reductions() {
    cleanup(&[&UNLIMITED, &REDUCTION], 9, 9);
}

#[test]
fn the_latest_of_no_maximum_and_a_set_size_applies() {
    let g = game(&[&UNLIMITED, &SET]);
    assert_eq!(maximum_hand(&g.s, &g.t, g.me), 5);
    let g = game(&[&SET, &UNLIMITED]);
    assert_eq!(maximum_hand(&g.s, &g.t, g.me), u32::MAX);
}
