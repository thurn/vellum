// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightstall Inquisitor {W}
//! Creature — Angel Wizard, 2/1
//!
//! Vigilance
//! When this creature enters, each opponent exiles a card from their hand and may play that card
//! for as long as it remains exiled. Each spell cast this way costs {1} more to cast. Each land
//! played this way enters tapped.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightstallInquisitor
    .keywords(Keywords::VIGILANCE)
    .abilities(&[when_enters(&for_each_player(
        Players::EachOpponent,
        &sequence(&[
            choose(
                that_player(),
                hand_of(&that_player()),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Exile, Place::None),
            ),
            exile(those()),
            permit_cast(
                that_player(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN
                    .costing_more(1)
                    .played()
                    .lands_entering_tapped(),
            ),
        ]),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
