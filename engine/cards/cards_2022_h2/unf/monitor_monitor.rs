// Generated from the card store by `just card header`: notes go below the end marker.
//! Monitor Monitor {2}{U}{U}
//! Creature — Human Employee, 2/5
//!
//! When this creature enters, open an Attraction. (Put the top card of your Attraction deck onto
//! the battlefield.)
//! Once each turn, you may pay {1} to reroll one or more dice you rolled.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MonitorMonitor
    .abilities(&[
        when_enters(&open_attractions(you(), 1)),
        Ability::replacing(&Replacement::rerolls_dice_once_each_turn(1)),
    ])
    .card();
