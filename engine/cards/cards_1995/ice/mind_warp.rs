// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Warp {X}{3}{B}
//! Sorcery
//!
//! Look at target player's hand and choose X cards from it. That player discards those cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindWarp
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            look_at(you(), hand_of(&target_player())),
            Effect::ChooseCards {
                player: you(),
                among: cards_in(Zone::Hand, &target_player(), Filter::Any),
                count: Amount::X,
                limit: PickLimit::Exactly,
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
