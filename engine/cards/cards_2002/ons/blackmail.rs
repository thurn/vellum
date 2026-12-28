// Generated from the card store by `just card header`: notes go below the end marker.
//! Blackmail {B}
//! Sorcery
//!
//! Target player reveals three cards from their hand and you choose one of them. That player
//! discards that card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Blackmail
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            Effect::ChooseCards {
                player: target_player(),
                among: hand_of(&target_player()),
                count: Amount::Fixed(3),
                limit: PickLimit::Exactly,
                prompt: Prompt::new(Purpose::Choose),
            },
            reveal(those()),
            choose(you(), those(), Prompt::new(Purpose::Choose).most(1)),
            discard_cards(those()),
        ]))])
    .card();
