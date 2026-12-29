// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon Man, Reformed Robot {2}{W}{U}
//! Legendary Artifact Creature — Dragon Robot, */5
//!
//! Flying
//! Dragon Man's power is equal to the greatest mana value among noncreature permanents you control
//! and noncreature cards in your graveyard.
//! You may cast this card from your graveyard by discarding a card in addition to paying its other
//! costs.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonManReformedRobot
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[power_is(&Amount::Greatest(
            Stat::ManaValue,
            &Objects::And(
                &permanents(Filter::All(&[
                    Filter::Not(&Filter::Types(Types::CREATURE)),
                    yours(),
                ])),
                &cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Not(&Filter::Types(Types::CREATURE)),
                ),
            ),
        ))],
    })])
    .casting(&[CastingOption::FromGraveyard {
        only_if: None,
        parts: &[CostPart::Chosen(
            CostAction::Discard,
            Chosen {
                zone: Zone::Hand,
                filter: Filter::Any,
                other: false,
                measure: Measure::Count(1),
            },
        )],
        enters_with: None,
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Dragon Man reads greatest noncreature mana value on battlefield and graveyard",
    )
    .battlefield(P0, &[Card::DragonManReformedRobot, Card::SolRing])
    .graveyard(P0, &[Card::Divination])
    .interaction(&[Card::SolRing, Card::Divination])
    .actions(&[ME.pt(Card::DragonManReformedRobot, 3, 5)])];
}
