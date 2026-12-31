// Generated from the card store by `just card header`: notes go below the end marker.
//! Eliminate {1}{B}
//! Instant
//!
//! Destroy target creature or planeswalker with mana value 3 or less.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Eliminate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most(3)]),
                Filter::All(&[Filter::Types(Types::PLANESWALKER), mana_value_at_most(3)]),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("Eliminate destroys a planeswalker")
        .interaction(&[Card::BasriKet])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[Card::Swamp, Card::Swamp])
        .hand(P0, &[Card::Eliminate])
        .library(P0, &[Card::Island; 20])
        .battlefield(P1, &[Card::BasriKet])
        .library(P1, &[Card::Island; 20])
        .actions(&[
            Action::cast(P0, Card::Eliminate),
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
