// Generated from the card store by `just card header`: notes go below the end marker.
//! Study
//! Land
//!
//! This land enters tapped.
//! {T}: Add {W} or {U}.
//! {4}, {T}: Investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token:
//! Draw a card.")
// End of the generated card header.
// Provisional (unread eaf42fe571cd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::Study
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0011,
            amount: 1,
        }),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&investigate()),
    ])
    .card()
    .creating(&[&crate::tokens::CLUE]);
