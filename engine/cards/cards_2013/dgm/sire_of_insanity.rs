// Generated from the card store by `just card header`: notes go below the end marker.
//! Sire of Insanity {4}{B}{R}
//! Creature — Demon, 6/4
//!
//! At the beginning of each end step, each player discards their hand.
// End of the generated card header.
// Provisional (unread 0c0b0edfedf9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SireOfInsanity
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .effect(&discard_cards(hand_of(&each_player()))),
    ])
    .card();
