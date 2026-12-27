// Generated from the card store by `just card header`: notes go below the end marker.
//! Peak Eruption {2}{R}
//! Sorcery
//!
//! Destroy target Mountain. Peak Eruption deals 3 damage to that land's controller.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PeakEruption
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Mountain),
        ))
        .effect(&sequence(&[
            destroy(target()),
            deal_damage_to(controller_of(target()), 3),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Land))])])
    .card();
