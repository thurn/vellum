// Generated from the card store by `just card header`: notes go below the end marker.
//! Pinecone Strike {1}{R}
//! Instant
//!
//! Choose one or both —
//! • Pinecone Strike deals 3 damage to target creature. If that creature would die this turn, exile
//! it instead.
//! • Destroy target artifact token.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PineconeStrike
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
            Mode::new(
                &sequence(&[
                    Effect::DealDamage {
                        to: Recipients::Permanents(target()),
                        amount: Amount::Fixed(3),
                    },
                    exile_instead_if_dies_this_turn(target()),
                ]),
                &[TargetSpec::creature()],
            ),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::permanent(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Token,
                ]))],
            ),
        ],
    ))])
    .card();
