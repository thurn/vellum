// Generated from the card store by `just card header`: notes go below the end marker.
//! Brood Birthing {1}{R}
//! Sorcery
//!
//! If you control an Eldrazi Spawn, create three 0/1 colorless Eldrazi Spawn creature tokens. They
//! have "Sacrifice this token: Add {C}." Otherwise, create one of those tokens.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SPAWN;

pub static CARD: CardDef = Printed::BroodBirthing
    .abilities(&[Ability::spell().effect(&if_else(
        exists(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Eldrazi),
            Filter::Subtype(Subtype::Spawn),
            Filter::Whose(&Players::You),
        ]))),
        &create_tokens(you(), &ELDRAZI_SPAWN, 3),
        &create_tokens(you(), &ELDRAZI_SPAWN, 1),
    ))])
    .card()
    .creating(&[&ELDRAZI_SPAWN]);
