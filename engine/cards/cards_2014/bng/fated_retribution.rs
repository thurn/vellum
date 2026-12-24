// Generated from the card store by `just card header`: notes go below the end marker.
//! Fated Retribution {4}{W}{W}{W}
//! Instant
//!
//! Destroy all creatures and planeswalkers. If it's your turn, scry 2.
// End of the generated card header.
// Provisional (unread fd994359598e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FatedRetribution
    .abilities(&[Ability::spell().effect(&sequence(&[
        destroy(permanents(Filter::AnyOf(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::PLANESWALKER),
        ]))),
        if_then(Condition::TurnOf(Players::You), &scry(you(), 2)),
    ]))])
    .card();
