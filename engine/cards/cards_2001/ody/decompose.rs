// Generated from the card store by `just card header`: notes go below the end marker.
//! Decompose {1}{B}
//! Sorcery
//!
//! Exile up to three target cards from a single graveyard.
// End of the generated card header.
// Provisional (unread 82be8229bc94, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Decompose
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(3, TargetKind::GraveyardCard, Filter::Any).same_owner())
        .effect(&exile(target()))])
    .card();
