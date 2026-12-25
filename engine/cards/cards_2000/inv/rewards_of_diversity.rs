// Generated from the card store by `just card header`: notes go below the end marker.
//! Rewards of Diversity {2}{W}
//! Enchantment
//!
//! Whenever an opponent casts a multicolored spell, you gain 4 life.
// End of the generated card header.
// Provisional (unread 2b9e25f6ae8d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RewardsOfDiversity
    .abilities(&[Ability::triggered(
        &const { Trigger::casts(Players::EachOpponent, Filter::Multicolored) },
    )
    .effect(&gain_life(you(), 4))])
    .card();
