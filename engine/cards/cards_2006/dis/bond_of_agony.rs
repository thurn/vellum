// Generated from the card store by `just card header`: notes go below the end marker.
//! Bond of Agony {X}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, pay X life.
//! Each other player loses X life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BondOfAgony
    .additional_cost(&[CostPart::LifeX])
    .abilities(&[Ability::spell().effect(&Effect::LoseLife {
        player: Players::EachOther(&Players::You),
        amount: Amount::X,
    })])
    .card();
