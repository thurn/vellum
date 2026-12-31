// Generated from the card store by `just card header`: notes go below the end marker.
//! Juju Bubble {1}
//! Artifact
//!
//! Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! When you play a card, sacrifice this artifact.
//! {2}: You gain 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JujuBubble
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{1}"))),
        Ability::triggered(&Trigger::plays_card(
            Players::You,
            ZoneSet::ALL,
            Filter::Any,
        ))
        .effect(&sacrifice(this())),
        Ability::activated(Cost::mana(mana("{2}"))).effect(&gain_life(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
