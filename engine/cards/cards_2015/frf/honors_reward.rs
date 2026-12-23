// Generated from the card store by `just card header`: notes go below the end marker.
//! Honor's Reward {2}{W}
//! Instant
//!
//! You gain 4 life. Bolster 2. (Choose a creature with the least toughness among creatures you
//! control and put two +1/+1 counters on it.)
// End of the generated card header.
// Phase draft b712046bad81: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HonorsReward
    .abilities(&[Ability::spell().effect(&sequence(&[gain_life(you(), 4), bolster(2)]))])
    .card();
