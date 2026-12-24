// Generated from the card store by `just card header`: notes go below the end marker.
//! Blade Instructor {2}{W}
//! Creature — Human Soldier, 3/1
//!
//! Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with
//! lesser power.)
// End of the generated card header.
// Provisional (unread 37aa8d859d7e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BladeInstructor
    .abilities(&[Ability::mentor()])
    .card();
