// Generated from the card store by `just card header`: notes go below the end marker.
//! School of Piranha {1}{U}
//! Creature — Fish, 3/3
//!
//! At the beginning of your upkeep, sacrifice this creature unless you pay {1}{U}.
// End of the generated card header.
// Provisional (unread d0c3d0878b51, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::SchoolOfPiranha
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{1}{U}"))),
        ])
        .card();
