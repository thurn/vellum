// Generated from the card store by `just card header`: notes go below the end marker.
//! Malicious Advice {X}{U}{B}
//! Instant
//!
//! Tap X target artifacts, creatures, and/or lands. You lose X life.
// End of the generated card header.
// Provisional (unread 2d6c613cbba0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaliciousAdvice
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::LAND),
            ]),
        ))
        .effect(&sequence(&[
            Effect::Tap(target()),
            Effect::LoseLife {
                player: you(),
                amount: Amount::X,
            },
        ]))])
    .card();
