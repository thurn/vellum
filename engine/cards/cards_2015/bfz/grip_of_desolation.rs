// Generated from the card store by `just card header`: notes go below the end marker.
//! Grip of Desolation {4}{B}{B}
//! Instant
//!
//! Devoid (This card has no color.)
//! Exile target creature and target land.
// End of the generated card header.
// Provisional (unread 3ca7ddf0fc54, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GripOfDesolation
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::creature(),
            TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::LAND)),
        ])
        .effect(&exile(Objects::And(&target(), &nth_target(1))))])
    .card();
