// Generated from the card store by `just card header`: notes go below the end marker.
//! Psychotic Episode {1}{B}{B}
//! Sorcery
//!
//! Target player reveals their hand and the top card of their library. You choose a card revealed
//! this way. That player puts the chosen card on the bottom of their library.
//! Madness {1}{B} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PsychoticEpisode
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&Effect::Choice(
                ChoiceEffect::RevealHandAndTopChooseBottom {
                    player: target_player(),
                },
            )),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{1}{B}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
