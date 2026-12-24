// Generated from the card store by `just card header`: notes go below the end marker.
//! Human Frailty {B}
//! Instant
//!
//! Destroy target Human creature.
// End of the generated card header.
// Provisional (unread 99fce1568400, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HumanFrailty
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Human),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
