// Generated from the card store by `just card header`: notes go below the end marker.
//! D'Avenant Trapper {2}{W}
//! Creature — Human Archer, 3/2
//!
//! Whenever you cast a historic spell, tap target creature an opponent controls. (Artifacts,
//! legendaries, and Sagas are historic.)
// End of the generated card header.
// Provisional (unread 079f908b3afc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DavenantTrapper
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Historic))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&Effect::Tap(target())),
    ])
    .card();
