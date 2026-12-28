// Generated from the card store by `just card header`: notes go below the end marker.
//! Rats' Feast {X}{B}
//! Sorcery
//!
//! Exile X target cards from a single graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RatsFeast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(TargetKind::GraveyardCard, Filter::Any).same_owner())
        .effect(&exile(target()))])
    .card();
