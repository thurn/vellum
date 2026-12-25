// Generated from the card store by `just card header`: notes go below the end marker.
//! Wavecrash Triton {2}{U}
//! Creature — Merfolk Wizard, 1/4
//!
//! Heroic — Whenever you cast a spell that targets this creature, tap target creature an opponent
//! controls. That creature doesn't untap during its controller's next untap step.
// End of the generated card header.
// Provisional (unread 7fb48038b17d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WavecrashTriton
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&sequence(&[
                Effect::Tap(target()),
                skip_next_untap(target()),
            ])),
    ])
    .card();
