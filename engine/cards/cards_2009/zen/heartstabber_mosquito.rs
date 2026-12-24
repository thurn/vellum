// Generated from the card store by `just card header`: notes go below the end marker.
//! Heartstabber Mosquito {3}{B}
//! Creature — Insect, 2/2
//!
//! Kicker {2}{B} (You may pay an additional {2}{B} as you cast this spell.)
//! Flying
//! When this creature enters, if it was kicked, destroy target creature.
// End of the generated card header.
// Provisional (unread e6889883dabb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeartstabberMosquito
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .target(&TargetSpec::creature())
        .effect(&destroy(target()))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}{B}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
