// Generated from the card store by `just card header`: notes go below the end marker.
//! Servant of Volrath {2}{B}
//! Creature — Minion, 3/3
//!
//! When this creature leaves the battlefield, sacrifice a creature.
// End of the generated card header.
// Provisional (unread 6653baedbe73, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ServantOfVolrath
    .abilities(&[
        Ability::triggered(&Trigger::LEAVES).effect(&sacrifice_chosen(
            you(),
            Filter::Types(Types::CREATURE),
            1,
        )),
    ])
    .card();
