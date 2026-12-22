// Generated from the card store by `just card header`: notes go below the end marker.
//! Thought Erasure {U}{B}
//! Sorcery
//!
//! Target opponent reveals their hand. You choose a nonland card from it. That player discards that
//! card.
//! Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
// End of the generated card header.
// Phase draft b33fc31ec9f8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThoughtErasure
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            sequence(&[
                reveal(hand_of(&target_player())),
                choose(
                    you(),
                    cards_in(Zone::Hand, &target_player(), nonland()),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                discard_cards(those()),
            ]),
            surveil(you(), 1),
        ]))])
    .card();
