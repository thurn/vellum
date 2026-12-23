// Generated from the card store by `just card header`: notes go below the end marker.
//! Stark Industries Executive {R}
//! Creature — Human Advisor, 1/2
//!
//! {2}, {T}: Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one
//! mana of any color.")
// End of the generated card header.
// Phase draft e8df62f1beb3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::StarkIndustriesExecutive
    .abilities(
        &[
            Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&create_tokens(
                you(),
                &TREASURE,
                1,
            )),
        ],
    )
    .card()
    .creating(&[&TREASURE]);
