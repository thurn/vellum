// Generated from the card store by `just card header`: notes go below the end marker.
//! Hyperion's Atomic Vision {1}{W}
//! Instant
//!
//! As an additional cost to cast this spell, you may behold a Hero. (You may choose a Hero you
//! control or reveal a Hero card from your hand.)
//! Destroy target tapped creature. If a Hero was beheld, scry 2. (Look at the top two cards of your
//! library, then put any number of them on the bottom and the rest on top in any order.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HyperionsAtomicVision
    .casting(&[CastingOption::Additional {
        cost: ManaCost::NONE,
        parts: &[CostPart::behold(&Filter::Subtype(Subtype::Hero))],
    }])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[creature(), Filter::Tapped]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            if_then(Condition::Paid(CastingKind::Additional), &scry(you(), 2)),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
