// Generated from the card store by `just card header`: notes go below the end marker.
//! Burrowing Razormaw {2}{G}
//! Creature — Beast, 4/2
//!
//! When this creature dies, mill four cards. (Put the top four cards of your library into your
//! graveyard.)
// End of the generated card header.
// Provisional (unread 68be92b8ebb2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurrowingRazormaw
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&mill(you(), 4))])
    .card();
