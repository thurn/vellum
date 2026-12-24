// Generated from the card store by `just card header`: notes go below the end marker.
//! Dispelling Exhale {1}{U}
//! Instant
//!
//! As an additional cost to cast this spell, you may behold a Dragon. (You may choose a Dragon you
//! control or reveal a Dragon card from your hand.)
//! Counter target spell unless its controller pays {2}. If a Dragon was beheld, counter that spell
//! unless its controller pays {4} instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DispellingExhale
    .casting(&[CastingOption::Additional {
        cost: ManaCost::NONE,
        parts: &[CostPart::behold(&Filter::Subtype(Subtype::Dragon))],
    }])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&if_else(
            Condition::Paid(CastingKind::Additional),
            &unless_its_controller_pays(&counter(target()), ManaCost::generic(4)),
            &unless_its_controller_pays(&counter(target()), ManaCost::generic(2)),
        ))])
    .card();
