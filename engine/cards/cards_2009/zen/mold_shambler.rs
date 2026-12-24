// Generated from the card store by `just card header`: notes go below the end marker.
//! Mold Shambler {3}{G}
//! Creature — Fungus Beast, 3/3
//!
//! Kicker {1}{G} (You may pay an additional {1}{G} as you cast this spell.)
//! When this creature enters, if it was kicked, destroy target noncreature permanent.
// End of the generated card header.
// Provisional (unread 61c96f409144, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoldShambler
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::CREATURE)),
        ))
        .effect(&destroy(target()))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}{G}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
