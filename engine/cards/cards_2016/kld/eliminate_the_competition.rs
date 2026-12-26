// Generated from the card store by `just card header`: notes go below the end marker.
//! Eliminate the Competition {4}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice X creatures.
//! Destroy X target creatures.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EliminateTheCompetition
    .additional_cost(&[CostPart::sacrifice_x(creature())])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(TargetKind::Permanent, creature()))
        .effect(&destroy(target()))])
    .card();
