// Generated from the card store by `just card header`: notes go below the end marker.
//! Flamehold Grappler {U}{R}{W}
//! Creature — Human Monk, 3/3
//!
//! First strike
//! When this creature enters, copy the next spell you cast this turn when you cast it. You may
//! choose new targets for the copy. (A copy of a permanent spell becomes a token.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlameholdGrappler
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        when_enters(&delay(1)),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any).next_this_turn())
            .effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .card();
