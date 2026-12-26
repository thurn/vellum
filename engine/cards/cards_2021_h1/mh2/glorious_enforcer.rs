// Generated from the card store by `just card header`: notes go below the end marker.
//! Glorious Enforcer {5}{W}{W}
//! Creature — Angel, 5/5
//!
//! Flying, lifelink
//! At the beginning of each combat, if you have more life than an opponent, this creature gains
//! double strike until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GloriousEnforcer
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[Ability::triggered(&Trigger::step(
        TurnStep::BeginningOfCombat,
        Players::EachPlayer,
    ))
    .only_if(&Condition::Compare(
        Amount::Life(Players::You),
        Comparison::MoreThan,
        Amount::Fewest(Players::EachOpponent, &Amount::Life(Players::You)),
    ))
    .effect(&modify(
        this(),
        &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        Duration::EndOfTurn,
    ))])
    .card();
