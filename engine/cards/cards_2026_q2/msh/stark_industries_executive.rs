// Generated from the card store by `just card header`: notes go below the end marker.
//! Stark Industries Executive {R}
//! Creature — Human Advisor, 1/2
//!
//! {2}, {T}: Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one
//! mana of any color.")
// End of the generated card header.
// Provisional (unread e8df62f1beb3, rulings, ui): `just set debt` says what is left to settle.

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
