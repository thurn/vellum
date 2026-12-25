// Generated from the card store by `just card header`: notes go below the end marker.
//! Viashino Cutthroat {2}{R}{R}
//! Creature — Lizard, 5/3
//!
//! Haste
//! At the beginning of the end step, return this creature to its owner's hand.
// End of the generated card header.
// Provisional (unread a943a2347b11, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViashinoCutthroat
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .effect(&return_to_hand(this())),
    ])
    .card();
