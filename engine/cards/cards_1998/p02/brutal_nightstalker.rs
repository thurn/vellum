// Generated from the card store by `just card header`: notes go below the end marker.
//! Brutal Nightstalker {3}{B}{B}
//! Creature — Nightstalker, 3/2
//!
//! When this creature enters, you may have target opponent discard a card.
// End of the generated card header.
// Provisional (unread 322ff37714e5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrutalNightstalker
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&may(you(), &discard(target_player(), 1)))])
    .card();
