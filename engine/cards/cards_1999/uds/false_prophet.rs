// Generated from the card store by `just card header`: notes go below the end marker.
//! False Prophet {2}{W}{W}
//! Creature — Human Cleric, 2/2
//!
//! When this creature dies, exile all creatures.
// End of the generated card header.
// Provisional (unread 6a49630316ee, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FalseProphet
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .effect(&exile(permanents(Filter::Types(Types::CREATURE))))])
    .card();
