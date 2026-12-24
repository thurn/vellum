// Generated from the card store by `just card header`: notes go below the end marker.
//! Pathrazer of Ulamog {11}
//! Creature — Eldrazi, 9/9
//!
//! Annihilator 3 (Whenever this creature attacks, defending player sacrifices three permanents of
//! their choice.)
//! This creature can't be blocked except by three or more creatures.
// End of the generated card header.
// Provisional (unread 4c5102999d47, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PathrazerOfUlamog
    .abilities(&[
        Ability::annihilator(3),
        Ability::rule_change(&blocked_by(Objects::This, BlockedBy::AtLeast(3))),
    ])
    .card();
