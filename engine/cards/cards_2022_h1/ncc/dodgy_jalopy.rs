// Generated from the card store by `just card header`: notes go below the end marker.
//! Dodgy Jalopy {2}{G}
//! Artifact — Vehicle, */5
//!
//! Trample
//! Dodgy Jalopy's power is equal to the greatest mana value among creatures you control.
//! Crew 3
//! Scavenge {2}{G} ({2}{G}, Exile this card from your graveyard: Put a number of +1/+1 counters
//! equal to this card's power on target creature. Scavenge only as a sorcery.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DodgyJalopy
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Greatest(
                Stat::ManaValue,
                &permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
            ))],
        }),
        Ability::crew(3),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
