// Generated from the card store by `just card header`: notes go below the end marker.
//! Benalish Emissary {2}{W}
//! Creature — Human Wizard, 1/4
//!
//! Kicker {1}{G} (You may pay an additional {1}{G} as you cast this spell.)
//! When this creature enters, if it was kicked, destroy target land.
// End of the generated card header.
// Provisional (unread 2f7e3a629e32, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BenalishEmissary
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&destroy(target()))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}{G}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
