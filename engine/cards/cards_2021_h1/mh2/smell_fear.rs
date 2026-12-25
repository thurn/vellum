// Generated from the card store by `just card header`: notes go below the end marker.
//! Smell Fear {1}{G}
//! Sorcery
//!
//! Proliferate. (Choose any number of permanents and/or players, then give each another counter of
//! each kind already there.)
//! Target creature you control fights up to one target creature you don't control.
// End of the generated card header.
// Provisional (unread 7030eaeae2ce, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SmellFear
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ]),
            ),
        ])
        .effect(&sequence(&[
            Effect::Proliferate,
            fight(target(), nth_target(1)),
        ]))])
    .card();
