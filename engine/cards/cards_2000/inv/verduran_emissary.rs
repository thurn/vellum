// Generated from the card store by `just card header`: notes go below the end marker.
//! Verduran Emissary {2}{G}
//! Creature — Human Wizard, 2/3
//!
//! Kicker {1}{R} (You may pay an additional {1}{R} as you cast this spell.)
//! When this creature enters, if it was kicked, destroy target artifact. It can't be regenerated.
// End of the generated card header.
// Provisional (unread 6925a1f3710b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VerduranEmissary
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&destroy_without_regeneration(target()))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}{R}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
