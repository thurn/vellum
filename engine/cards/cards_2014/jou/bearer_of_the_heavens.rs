// Generated from the card store by `just card header`: notes go below the end marker.
//! Bearer of the Heavens {7}{R}
//! Creature — Giant, 10/10
//!
//! When this creature dies, destroy all permanents at the beginning of the next end step.
// End of the generated card header.
// Provisional (unread 3c352ec5f18a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BearerOfTheHeavens
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&delay(1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&destroy(permanents(Filter::Any))),
    ])
    .card();
