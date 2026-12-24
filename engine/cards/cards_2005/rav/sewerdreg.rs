// Generated from the card store by `just card header`: notes go below the end marker.
//! Sewerdreg {3}{B}{B}
//! Creature — Spirit, 3/3
//!
//! Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
//! Sacrifice this creature: Exile target card from a graveyard.
// End of the generated card header.
// Provisional (unread c2b4f7d02c3a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sewerdreg
    .keywords(Keywords::SWAMPWALK)
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
        .effect(&exile(target()))])
    .card();
