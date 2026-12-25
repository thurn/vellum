// Generated from the card store by `just card header`: notes go below the end marker.
//! Viashino Sandscout {1}{R}
//! Creature — Lizard Scout, 2/1
//!
//! Haste (This creature can attack and {T} as soon as it comes under your control.)
//! At the beginning of the end step, return this creature to its owner's hand. (Return it only if
//! it's on the battlefield.)
// End of the generated card header.
// Provisional (unread 82f58a8b4778, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViashinoSandscout
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .effect(&return_to_hand(this())),
    ])
    .card();
