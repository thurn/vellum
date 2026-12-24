// Generated from the card store by `just card header`: notes go below the end marker.
//! Hungry Mist {2}{G}{G}
//! Creature — Elemental, 6/2
//!
//! At the beginning of your upkeep, sacrifice this creature unless you pay {G}{G}.
// End of the generated card header.
// Provisional (unread a65fb5253efe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::HungryMist
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{G}{G}"))),
        ])
        .card();
