// Generated from the card store by `just card header`: notes go below the end marker.
//! Parhelion Patrol {3}{W}
//! Creature — Human Knight, 2/3
//!
//! Flying
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with
//! lesser power.)
// End of the generated card header.
// Provisional (unread ea8f69f54412, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ParhelionPatrol
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::mentor()])
    .card();
