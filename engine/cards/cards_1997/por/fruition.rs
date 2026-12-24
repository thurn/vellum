// Generated from the card store by `just card header`: notes go below the end marker.
//! Fruition {G}
//! Sorcery
//!
//! You gain 1 life for each Forest on the battlefield.
// End of the generated card header.
// Provisional (unread ad73dea0e936, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Fruition
    .abilities(&[Ability::spell().effect(&Effect::GainLife {
        player: you(),
        amount: Amount::Count(&permanents(Filter::Subtype(Subtype::Forest))),
    })])
    .card();
