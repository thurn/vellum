// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunhome Stalwart {1}{W}
//! Creature — Human Soldier, 2/2
//!
//! First strike (This creature deals combat damage before creatures without first strike.)
//! Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with
//! lesser power.)
// End of the generated card header.
// Provisional (unread 13d55851f330, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunhomeStalwart
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::mentor()])
    .card();
