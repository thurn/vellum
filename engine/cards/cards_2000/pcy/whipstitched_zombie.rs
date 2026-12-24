// Generated from the card store by `just card header`: notes go below the end marker.
//! Whipstitched Zombie {1}{B}
//! Creature — Zombie, 2/2
//!
//! At the beginning of your upkeep, sacrifice this creature unless you pay {B}.
// End of the generated card header.
// Provisional (unread facd9b28a317, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::WhipstitchedZombie
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{B}"))),
        ])
        .card();
