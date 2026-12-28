// Generated from the card store by `just card header`: notes go below the end marker.
//! Withering Gaze {2}{U}
//! Sorcery
//!
//! Target opponent reveals their hand. You draw a card for each Forest and green card in it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WitheringGaze
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            Effect::Draw {
                player: you(),
                count: Amount::Count(&cards_in(
                    Zone::Hand,
                    &target_player(),
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Forest),
                        Filter::Colors(Colors::GREEN),
                    ]),
                )),
            },
        ]))])
    .wordings(&[Wording::of(0).says_you().refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
