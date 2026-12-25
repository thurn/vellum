// Generated from the card store by `just card header`: notes go below the end marker.
//! Fumarole {3}{B}{R}
//! Sorcery
//!
//! As an additional cost to cast this spell, pay 3 life.
//! Destroy target creature and target land.
// End of the generated card header.
// Provisional (unread 6624e65e4c0c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Fumarole
    .additional_cost(&[CostPart::Life(3)])
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::creature(),
            TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::LAND)),
        ])
        .effect(&destroy(Objects::And(&target(), &nth_target(1))))])
    .card();
