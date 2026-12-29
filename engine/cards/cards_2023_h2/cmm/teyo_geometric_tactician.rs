// Generated from the card store by `just card header`: notes go below the end marker.
//! Teyo, Geometric Tactician {2}{W}
//! Legendary Planeswalker — Teyo, loyalty 3
//!
//! When Teyo enters, create a 0/4 white Wall creature token with defender and flying.
//! +1: You and target opponent each draw a card.
//! −2: Choose left or right. Until your next turn, each player may attack only the nearest opponent
//! in the last chosen direction and planeswalkers controlled by that opponent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SeatDirection;

// Token printings as made by: Teyo, Geometric Tactician
static WALL: CardDef = Token::WallToken
    .keywords(Keywords::DEFENDER.union(Keywords::FLYING))
    .card();

/// "Each player may attack only the nearest opponent in [this] direction."
const fn nearest(direction: SeatDirection) -> RuleChange {
    RuleChange {
        players: Players::EachPlayer,
        what: Governed::AttackNearest(direction),
        when: When::AsUsual,
    }
}
static LEFT: RuleChange = nearest(SeatDirection::Left);
static RIGHT: RuleChange = nearest(SeatDirection::Right);

pub static CARD: CardDef = Printed::TeyoGeometricTactician
    .abilities(&[
        when_enters(&create_tokens(you(), &WALL, 1)),
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[draw(you(), 1), draw(target_player(), 1)])),
        Ability::activated(Cost::loyalty(-2)).effect(&one_of(&[
            change_rule(&LEFT, Duration::UntilYourNextTurn),
            change_rule(&RIGHT, Duration::UntilYourNextTurn),
        ])),
    ])
    .card()
    .creating(&[&WALL]);
