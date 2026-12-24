// Generated from the card store by `just card header`: notes go below the end marker.
//! Abzan Skycaptain {3}{W}
//! Creature — Bird Soldier, 2/2
//!
//! Flying
//! When this creature dies, bolster 2. (Choose a creature with the least toughness among creatures
//! you control and put two +1/+1 counters on it.)
// End of the generated card header.
// Provisional (unread 82cf696bb865, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbzanSkycaptain
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&bolster(2))])
    .card();
