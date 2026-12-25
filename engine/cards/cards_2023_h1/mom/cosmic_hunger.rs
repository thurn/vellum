// Generated from the card store by `just card header`: notes go below the end marker.
//! Cosmic Hunger {1}{G}
//! Instant
//!
//! Target creature you control deals damage equal to its power to another target creature,
//! planeswalker, or battle.
// End of the generated card header.
// Provisional (unread 59019fa4dcc1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CosmicHunger
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Types(Types::BATTLE),
                ]),
            )
            .distinct(),
        ])
        .effect(&damage_from(
            target(),
            &Recipients::Permanents(nth_target(1)),
            Amount::Power(target()),
        ))])
    .card();
