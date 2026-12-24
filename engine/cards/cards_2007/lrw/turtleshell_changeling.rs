// Generated from the card store by `just card header`: notes go below the end marker.
//! Turtleshell Changeling {3}{U}
//! Creature — Shapeshifter, 1/4
//!
//! Changeling (This card is every creature type.)
//! {1}{U}: Switch this creature's power and toughness until end of turn.
// End of the generated card header.
// Provisional (unread 2adf951b7a25, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TurtleshellChangeling
    .keywords(Keywords::CHANGELING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{U}"))).effect(&modify(
            this(),
            &[Modification::SwitchPt],
            Duration::EndOfTurn,
        )),
    ])
    .card();
