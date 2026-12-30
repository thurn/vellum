// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Spymaster {2}{R}
//! Creature — Goblin Rogue, 2/1
//!
//! First strike
//! At the beginning of each opponent's end step, that player creates a 1/1 red Goblin creature
//! token with "Creatures you control attack each combat if able."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static GOBLIN: CardDef = Token::GoblinToken
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustAttack(permanents(creature_you_control())),
        when: When::AsUsual,
    })])
    .card();

pub static CARD: CardDef = Printed::GoblinSpymaster
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachOpponent))
            .effect(&create_tokens(Players::ThatPlayer, &GOBLIN, 1)),
    ])
    .card()
    .creating(&[&GOBLIN]);
