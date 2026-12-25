// Generated from the card store by `just card header`: notes go below the end marker.
//! Kitesail Cleric {W}
//! Creature — Kor Cleric, 1/1
//!
//! Kicker {2}{W} (You may pay an additional {2}{W} as you cast this spell.)
//! Flying
//! When this creature enters, if it was kicked, tap up to two target creatures.
// End of the generated card header.
// Provisional (unread 52113b089844, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KitesailCleric
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&Effect::Tap(target()))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}{W}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
