// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanity Gnawers {1}{B}{R}
//! Creature — Rat, 1/1
//!
//! When this creature enters, target player discards a card at random.
// End of the generated card header.
// Provisional (unread 903af115a6d1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SanityGnawers
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::player())
        .effect(&discard_at_random(target_player(), Amount::Fixed(1)))])
    .card();
