// Generated from the card store by `just card header`: notes go below the end marker.
//! Heed the Mists {3}{U}{U}
//! Sorcery — Arcane
//!
//! Mill a card, then draw cards equal to the milled card's mana value.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeedTheMists
    .abilities(&[Ability::spell().effect(&sequence(&[
        mill(you(), 1),
        Effect::Draw {
            player: you(),
            count: Amount::ManaValue(those()),
        },
    ]))])
    .card();
