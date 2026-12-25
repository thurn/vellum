// Generated from the card store by `just card header`: notes go below the end marker.
//! Ballroom
//! Land
//!
//! This land enters tapped.
//! {T}: Add {W} or {B}.
//! {4}, {T}: Investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token:
//! Draw a card.")
// End of the generated card header.
// Provisional (unread 486e7df2c153, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::Ballroom
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0101,
            amount: 1,
        }),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&investigate()),
    ])
    .card()
    .creating(&[&crate::tokens::CLUE]);
