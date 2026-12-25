// Generated from the card store by `just card header`: notes go below the end marker.
//! Lounge
//! Land
//!
//! This land enters tapped.
//! {T}: Add {B} or {G}.
//! {4}, {T}: Investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token:
//! Draw a card.")
// End of the generated card header.
// Provisional (unread d97f69055fe6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::Lounge
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0100,
            amount: 1,
        }),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&investigate()),
    ])
    .card()
    .creating(&[&crate::tokens::CLUE]);
