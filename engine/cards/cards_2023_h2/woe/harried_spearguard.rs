// Generated from the card store by `just card header`: notes go below the end marker.
//! Harried Spearguard {R}
//! Creature — Human Soldier, 1/1
//!
//! Haste
//! When this creature dies, create a 1/1 black Rat creature token with "This token can't block."
// End of the generated card header.
// Provisional (unread 63e1311e4153, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Harried Spearguard
static RAT: CardDef = Token::RatToken
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();

pub static CARD: CardDef = Printed::HarriedSpearguard
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &RAT, 1))])
    .card()
    .creating(&[&RAT]);
