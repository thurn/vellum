// Generated from the card store by `just card header`: notes go below the end marker.
//! March of Wretched Sorrow {X}{B}
//! Instant
//!
//! As an additional cost to cast this spell, you may exile any number of black cards from your
//! hand. This spell costs {2} less to cast for each card exiled this way.
//! March of Wretched Sorrow deals X damage to target creature or planeswalker and you gain X life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarchOfWretchedSorrow
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::X,
            },
            Effect::GainLife {
                player: you(),
                amount: Amount::X,
            },
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .casting(&[CastingOption::ReducingExileFromHand {
        filter: Filter::Colors(Colors::BLACK),
        less: 2,
    }])
    .card();
