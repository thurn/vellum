// Generated from the card store by `just card header`: notes go below the end marker.
//! Chimil, the Inner Sun {6}
//! Legendary Artifact
//!
//! Spells you control can't be countered.
//! At the beginning of your end step, discover 5. (Exile cards from the top of your library until
//! you exile a nonland card with mana value 5 or less. Cast it without paying its mana cost or put
//! it into your hand. Put the rest on the bottom in a random order.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DISCOVER: Effect = discover!(Amount::Fixed(5));

pub static CARD: CardDef = Printed::ChimilTheInnerSun
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Counter(Objects::All {
                zone: Zone::Stack,
                filter: Filter::Any,
            }),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&DISCOVER),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
