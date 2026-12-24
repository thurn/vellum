// Generated from the card store by `just card header`: notes go below the end marker.
//! Honor's Reward {2}{W}
//! Instant
//!
//! You gain 4 life. Bolster 2. (Choose a creature with the least toughness among creatures you
//! control and put two +1/+1 counters on it.)
// End of the generated card header.
// Provisional (unread b712046bad81, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HonorsReward
    .abilities(&[Ability::spell().effect(&sequence(&[gain_life(you(), 4), bolster(2)]))])
    .card();
