// Generated from the card store by `just card header`: notes go below the end marker.
//! Scrapbasket {4}
//! Artifact Creature — Scarecrow, 3/2
//!
//! {1}: This creature becomes all colors until end of turn.
// End of the generated card header.
// Provisional (unread e0dfbb49956d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Scrapbasket
    .abilities(
        &[Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[Modification::SetColors(
                Colors::WHITE
                    .union(Colors::BLUE)
                    .union(Colors::BLACK)
                    .union(Colors::RED)
                    .union(Colors::GREEN),
            )],
            Duration::EndOfTurn,
        ))],
    )
    .card();
