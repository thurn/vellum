// Generated from the card store by `just card header`: notes go below the end marker.
//! Darba {3}{G}
//! Creature — Bird Beast, 5/4
//!
//! At the beginning of your upkeep, sacrifice this creature unless you pay {G}{G}.
// End of the generated card header.
// Provisional (unread 97445ccee8c7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::Darba
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{G}{G}"))),
        ])
        .card();
