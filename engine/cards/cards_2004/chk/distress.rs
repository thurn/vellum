// Generated from the card store by `just card header`: notes go below the end marker.
//! Distress {B}{B}
//! Sorcery
//!
//! Target player reveals their hand. You choose a nonland card from it. That player discards that
//! card.
// End of the generated card header.
// Provisional (unread c0a46935d371, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Distress
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(Zone::Hand, &target_player(), nonland()),
                Prompt::new(Purpose::Choose).most(1),
            ),
            discard_cards(those()),
        ]))])
    .card();
