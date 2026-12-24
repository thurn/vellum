// Generated from the card store by `just card header`: notes go below the end marker.
//! True Polymorph {4}{U}{U}
//! Instant
//!
//! Target artifact or creature becomes a copy of another target artifact or creature.
// End of the generated card header.
// Provisional (unread 17ff83630c55, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TruePolymorph
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
            ),
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
            )
            .distinct(),
        ])
        .effect(&become_copy(target(), nth_target(1), Duration::Indefinite))])
    .card();
