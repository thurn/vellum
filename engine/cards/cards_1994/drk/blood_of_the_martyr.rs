// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood of the Martyr {W}{W}{W}
//! Instant
//!
//! Until end of turn, if damage would be dealt to any creature, you may have that damage dealt to
//! you instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodOfTheMartyr
    .abilities(&[Ability::spell().effect(&may_take_damage_to_creatures())])
    .card();
