// Generated from the card store by `just card header`: notes go below the end marker.
//! Sky Hussar {3}{W}{U}
//! Creature — Human Knight, 4/3
//!
//! Flying
//! When this creature enters, untap all creatures you control.
//! Forecast — Tap two untapped white and/or blue creatures you control, Reveal this card from your
//! hand: Draw a card. (Activate only during your upkeep and only once each turn.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Tap two untapped white and/or blue creatures you control, Reveal this card from your hand".
static FORECAST: [CostPart; 2] = [
    CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::AnyOf(&[Filter::Colors(Colors::WHITE), Filter::Colors(Colors::BLUE)]),
            ]),
            other: false,
            measure: Measure::Count(2),
        },
    ),
    CostPart::This(CostAction::Reveal),
];

pub static CARD: CardDef = Printed::SkyHussar
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&Effect::Untap(permanents(creature_you_control()))),
        Ability::forecast_tapping(&FORECAST, &draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
