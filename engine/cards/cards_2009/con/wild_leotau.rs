// Generated from the card store by `just card header`: notes go below the end marker.
//! Wild Leotau {2}{G}{G}
//! Creature — Cat, 5/4
//!
//! At the beginning of your upkeep, sacrifice this creature unless you pay {G}.
// End of the generated card header.
// Provisional (unread b0892e36ffa2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::WildLeotau
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{G}"))),
        ])
        .card();
