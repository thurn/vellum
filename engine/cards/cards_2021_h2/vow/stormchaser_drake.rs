// Generated from the card store by `just card header`: notes go below the end marker.
//! Stormchaser Drake {1}{U}
//! Creature — Drake, 2/1
//!
//! Flying
//! Whenever this creature becomes the target of a spell you control, draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormchaserDrake
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL.whose(Players::You))
            .effect(&draw(you(), 1)),
    ])
    .card();
