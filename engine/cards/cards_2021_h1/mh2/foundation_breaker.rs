// Generated from the card store by `just card header`: notes go below the end marker.
//! Foundation Breaker {3}{G}
//! Creature — Elemental, 2/2
//!
//! When this creature enters, you may destroy target artifact or enchantment.
//! Evoke {1}{G} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it
//! enters.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FoundationBreaker
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
            ))
            .effect(&may(you(), &destroy(target()))),
        Ability::evoke(),
    ])
    .casting(&[CastingOption::Evoke {
        cost: mana("{1}{G}"),
        parts: &[],
    }])
    .card();
