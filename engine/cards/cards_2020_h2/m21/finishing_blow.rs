// Generated from the card store by `just card header`: notes go below the end marker.
//! Finishing Blow {4}{B}
//! Instant
//!
//! Destroy target creature or planeswalker.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FinishingBlow
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("Finishing Blow destroys a planeswalker")
        .interaction(&[Card::BasriKet])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
            ],
        )
        .hand(P0, &[Card::FinishingBlow])
        .library(P0, &[Card::Island; 20])
        .battlefield(P1, &[Card::BasriKet])
        .library(P1, &[Card::Island; 20])
        .actions(&[
            Action::cast(P0, Card::FinishingBlow),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PostcombatMain,
            },
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Graveyard,
                card: Some(Card::BasriKet),
                count: 1,
            }),
        ])];
}
