// Generated from the card store by `just card header`: notes go below the end marker.
//! Vengeful Dreams {W}{W}
//! Instant
//!
//! As an additional cost to cast this spell, discard X cards.
//! Exile X target attacking creatures.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VengefulDreams
    .additional_cost(&[CostPart::discard_x()])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&exile(target()))])
    .card();
