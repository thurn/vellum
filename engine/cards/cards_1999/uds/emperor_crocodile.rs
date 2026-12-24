// Generated from the card store by `just card header`: notes go below the end marker.
//! Emperor Crocodile {3}{G}
//! Creature — Crocodile, 5/5
//!
//! When you control no other creatures, sacrifice this creature.
// End of the generated card header.
// Provisional (unread e721a3b9bcfc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmperorCrocodile
    .abilities(&[Ability::triggered(&Trigger::state(&Condition::Compare(
        Amount::Count(&Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            yours(),
        ])))),
        Comparison::Equal,
        Amount::Fixed(0),
    )))
    .effect(&sacrifice(this()))])
    .card();
