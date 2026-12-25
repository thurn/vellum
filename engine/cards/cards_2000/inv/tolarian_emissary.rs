// Generated from the card store by `just card header`: notes go below the end marker.
//! Tolarian Emissary {2}{U}
//! Creature — Human Wizard, 1/2
//!
//! Kicker {1}{W} (You may pay an additional {1}{W} as you cast this spell.)
//! Flying
//! When this creature enters, if it was kicked, destroy target enchantment.
// End of the generated card header.
// Provisional (unread 5651ff98280d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TolarianEmissary
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&destroy(target()))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}{W}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
