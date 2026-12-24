// Generated from the card store by `just card header`: notes go below the end marker.
//! Treasure Dredger {1}{B}
//! Creature — Human Rogue, 2/2
//!
//! {1}, {T}, Pay 1 life: Create a Treasure token. (It's an artifact with "{T}, Sacrifice this
//! token: Add one mana of any color.")
// End of the generated card header.
// Provisional (unread e205d002df03, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::TreasureDredger
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::Life(1)]))
            .effect(&create_tokens(you(), &TREASURE, 1)),
    ])
    .card()
    .creating(&[&TREASURE]);
