// Generated from the card store by `just card header`: notes go below the end marker.
//! Chittering Rats {1}{B}{B}
//! Creature — Rat, 2/2
//!
//! When this creature enters, target opponent puts a card from their hand on top of their library.
// End of the generated card header.
// Provisional (unread 4edf507c8788, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChitteringRats
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&put_back(target_player(), 1))])
    .card();
