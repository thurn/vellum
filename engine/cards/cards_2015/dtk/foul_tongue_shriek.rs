// Generated from the card store by `just card header`: notes go below the end marker.
//! Foul-Tongue Shriek {B}
//! Instant
//!
//! Target opponent loses 1 life for each attacking creature you control. You gain that much life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FoulTongueShriek
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            Effect::LoseLife {
                player: target_player(),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Attacking,
                ]))),
            },
            Effect::GainLife {
                player: you(),
                amount: Amount::ThatMany,
            },
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
