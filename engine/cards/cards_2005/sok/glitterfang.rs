// Generated from the card store by `just card header`: notes go below the end marker.
//! Glitterfang {R}
//! Creature — Spirit, 1/1
//!
//! Haste
//! At the beginning of the end step, return this creature to its owner's hand.
// End of the generated card header.
// Provisional (unread fa8e3e622942, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Glitterfang
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .effect(&return_to_hand(this())),
    ])
    .card();
