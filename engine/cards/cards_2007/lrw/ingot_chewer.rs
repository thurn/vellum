// Generated from the card store by `just card header`: notes go below the end marker.
//! Ingot Chewer {4}{R}
//! Creature — Elemental, 3/3
//!
//! When this creature enters, destroy target artifact.
//! Evoke {R} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it
//! enters.)
// End of the generated card header.
// Provisional (unread f4addef341e2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IngotChewer
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&destroy(target())),
        Ability::evoke(),
    ])
    .casting(&[CastingOption::Evoke {
        cost: mana("{R}"),
        parts: &[],
    }])
    .card();
