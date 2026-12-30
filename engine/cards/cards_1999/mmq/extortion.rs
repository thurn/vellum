// Generated from the card store by `just card header`: notes go below the end marker.
//! Extortion {3}{B}{B}
//! Sorcery
//!
//! Look at target player's hand and choose up to two cards from it. That player discards those
//! cards.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Extortion
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            look_at(you(), hand_of(&target_player())),
            Effect::ChooseCards {
                player: you(),
                among: cards_in(Zone::Hand, &target_player(), Filter::Any),
                count: Amount::Fixed(2),
                limit: PickLimit::UpTo,
                prompt: Prompt::new(Purpose::Choose),
            },
            discard_cards(those()),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
