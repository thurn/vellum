// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashnod's Altar {3}
//! Artifact
//!
//! Sacrifice a creature: Add {C}{C}.
// End of the generated card header.
// Provisional (unread a2bd39d7810b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AshnodsAltar
    .abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::sacrifice(Filter::Types(Types::CREATURE))]),
        ManaSet::of(ManaColor::Colorless, 2),
    )])
    .card();
