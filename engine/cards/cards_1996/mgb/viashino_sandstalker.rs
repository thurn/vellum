// Generated from the card store by `just card header`: notes go below the end marker.
//! Viashino Sandstalker {1}{R}{R}
//! Creature — Lizard Warrior, 4/2
//!
//! Haste (This creature can attack and {T} as soon as it comes under your control.)
//! At the beginning of the end step, return this creature to its owner's hand. (Return it only if
//! it's on the battlefield.)
// End of the generated card header.
// Provisional (unread 2c73ebdbd0ba, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViashinoSandstalker
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .effect(&return_to_hand(this())),
    ])
    .card();
