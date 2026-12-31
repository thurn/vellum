// Generated from the card store by `just card header`: notes go below the end marker.
//! Bazaar of Wonders {3}{U}{U}
//! World Enchantment
//!
//! When this enchantment enters, exile all graveyards.
//! Whenever a player casts a spell, counter it if a card with the same name is in a graveyard or a
//! nontoken permanent with the same name is on the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NAMED_AS_IT: Filter = Filter::SameNameAs(&Objects::TriggeredOn);

pub static CARD: CardDef = Printed::BazaarOfWonders
    .abilities(&[
        when_enters(&exile(Objects::All {
            zone: Zone::Graveyard,
            filter: Filter::Any,
        })),
        Ability::triggered(&Trigger::casts(Players::EachPlayer, Filter::Any)).effect(&if_then(
            Condition::Compare(
                Amount::Count(&Objects::And(
                    &cards_in(Zone::Graveyard, &Players::EachPlayer, NAMED_AS_IT),
                    &permanents(Filter::All(&[Filter::Not(&Filter::Token), NAMED_AS_IT])),
                )),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &counter(Objects::TriggeredOn),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
