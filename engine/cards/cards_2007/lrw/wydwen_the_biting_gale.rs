// Generated from the card store by `just card header`: notes go below the end marker.
//! Wydwen, the Biting Gale {2}{U}{B}
//! Legendary Creature — Faerie Wizard, 3/3
//!
//! Flash
//! Flying
//! {U}{B}, Pay 1 life: Return Wydwen to its owner's hand.
// End of the generated card header.
// Provisional (unread 21f56109f653, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WydwenTheBitingGale
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}{B}"), &[CostPart::Life(1)]))
            .effect(&return_to_hand(this())),
    ])
    .card();
