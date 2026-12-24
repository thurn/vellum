// Generated from the card store by `just card header`: notes go below the end marker.
//! Spiteful Blow {4}{B}{B}
//! Sorcery
//!
//! Destroy target creature and target land.
// End of the generated card header.
// Provisional (unread 92af984cc178, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpitefulBlow
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::creature(),
            TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::LAND)),
        ])
        .effect(&destroy(Objects::And(&target(), &nth_target(1))))])
    .card();
