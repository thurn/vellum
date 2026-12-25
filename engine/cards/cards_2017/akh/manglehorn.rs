// Generated from the card store by `just card header`: notes go below the end marker.
//! Manglehorn {2}{G}
//! Creature — Beast, 2/2
//!
//! When this creature enters, you may destroy target artifact.
//! Artifacts your opponents control enter tapped.
// End of the generated card header.
// Provisional (unread 3836e2a7dc0e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Manglehorn
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&may(you(), &destroy(target()))),
        Ability::replacing(&Replacement::enter_tapped(&Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::EachOpponent),
        ]))),
    ])
    .card();
