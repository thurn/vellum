// Generated from the card store by `just card header`: notes go below the end marker.
//! Harmony of Nature {2}{G}
//! Sorcery
//!
//! Tap any number of untapped creatures you control. You gain 4 life for each creature tapped this
//! way.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HarmonyOfNature
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_any_number(
            you(),
            cards_in(
                Zone::Battlefield,
                &you(),
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Not(&Filter::Tapped)]),
            ),
            Prompt::new(Purpose::Choose),
        ),
        Effect::Tap(those()),
        Effect::GainLife {
            player: you(),
            amount: Amount::Times(4, &Amount::ThatMany),
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
