// Generated from the card store by `just card header`: notes go below the end marker.
//! Market Gnome {W}
//! Artifact Creature — Gnome, 0/3
//!
//! When this creature dies, you gain 1 life and draw a card.
//! When this creature is exiled from the battlefield while you're activating a craft ability, you
//! gain 1 life and draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const GAIN_AND_DRAW: Effect = sequence(&[gain_life(you(), 1), draw(you(), 1)]);

pub static CARD: CardDef = Printed::MarketGnome
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&GAIN_AND_DRAW),
        Ability::triggered(&Trigger::EXILED_TO_CRAFT).effect(&GAIN_AND_DRAW),
    ])
    .card();
