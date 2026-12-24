// Generated from the card store by `just card header`: notes go below the end marker.
//! Kor Sanctifiers {2}{W}
//! Creature — Kor Cleric, 2/3
//!
//! Kicker {W} (You may pay an additional {W} as you cast this spell.)
//! When this creature enters, if it was kicked, destroy target artifact or enchantment.
// End of the generated card header.
// Provisional (unread b5b503e4a3cf, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KorSanctifiers
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&destroy(target()))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{W}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
