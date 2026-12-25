// Generated from the card store by `just card header`: notes go below the end marker.
//! Squirming Emergence {1}{B}{G}
//! Sorcery
//!
//! Fathomless descent — Return to the battlefield target nonland permanent card in your graveyard
//! with mana value less than or equal to the number of permanent cards in your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SquirmingEmergence
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Not(&Filter::Types(Types::LAND)),
                Filter::Whose(&Players::You),
                Filter::stat(
                    Stat::ManaValue,
                    Comparison::AtMost,
                    StatValue::Amount(&Amount::Count(&cards_in(
                        Zone::Graveyard,
                        &Players::You,
                        Filter::Types(Types::PERMANENT),
                    ))),
                ),
            ]),
        ))
        .effect(&return_to_battlefield(target()))])
    .flavor_words(&[FlavorWord::new(0, "Fathomless descent")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
