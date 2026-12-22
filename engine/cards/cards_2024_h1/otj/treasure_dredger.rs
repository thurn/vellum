// Generated from the card store by `just card header`: notes go below the end marker.
//! Treasure Dredger {1}{B}
//! Creature — Human Rogue, 2/2
//!
//! {1}, {T}, Pay 1 life: Create a Treasure token. (It's an artifact with "{T}, Sacrifice this
//! token: Add one mana of any color.")
// End of the generated card header.
// Phase draft e205d002df03: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::TreasureDredger
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::Life(1)]))
            .effect(&create_tokens(you(), &TREASURE, 1)),
    ])
    .card()
    .creating(&[&TREASURE]);
