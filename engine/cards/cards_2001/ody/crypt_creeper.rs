// Generated from the card store by `just card header`: notes go below the end marker.
//! Crypt Creeper {1}{B}
//! Creature — Zombie, 2/1
//!
//! Sacrifice this creature: Exile target card from a graveyard.
// End of the generated card header.
// Provisional (unread b98942758ef8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CryptCreeper
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
        .effect(&exile(target()))])
    .card();
