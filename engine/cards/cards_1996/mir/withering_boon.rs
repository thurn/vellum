// Generated from the card store by `just card header`: notes go below the end marker.
//! Withering Boon {1}{B}
//! Instant
//!
//! As an additional cost to cast this spell, pay 3 life.
//! Counter target creature spell.
// End of the generated card header.
// Provisional (unread 8d3ae714aa92, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WitheringBoon
    .additional_cost(&[CostPart::Life(3)])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&counter(target()))])
    .card();
