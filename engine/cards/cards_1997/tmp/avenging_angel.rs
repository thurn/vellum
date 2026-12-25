// Generated from the card store by `just card header`: notes go below the end marker.
//! Avenging Angel {3}{W}{W}
//! Creature — Angel, 3/3
//!
//! Flying
//! When this creature dies, you may put it on top of its owner's library.
// End of the generated card header.
// Provisional (unread 59639be5de92, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvengingAngel
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&may(
        you(),
        &put_into_library(that_card_from_your_graveyard(), LibraryPosition::Top),
    ))])
    .card();
