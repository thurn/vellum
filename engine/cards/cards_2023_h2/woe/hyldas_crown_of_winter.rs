// Generated from the card store by `just card header`: notes go below the end marker.
//! Hylda's Crown of Winter {3}
//! Legendary Artifact
//!
//! {1}, {T}: Tap target creature. This ability costs {1} less to activate during your turn.
//! {3}, Sacrifice Hylda's Crown of Winter: Draw a card for each tapped creature your opponents
//! control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HyldasCrownOfWinter
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .costs_less_by(&Amount::If {
                condition: &Condition::TurnOf(Players::You),
                then: &Amount::Fixed(1),
                otherwise: &Amount::Fixed(0),
            })
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::SACRIFICE])).effect(&Effect::Draw {
            player: you(),
            count: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
                Filter::Tapped,
            ]))),
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
