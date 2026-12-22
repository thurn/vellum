// Generated from the card store by `just card header`: notes go below the end marker.
//! Brainbite {2}{U}{B}
//! Sorcery
//!
//! Target opponent reveals their hand. You choose a card from it. That player discards that card.
//! Draw a card.
// End of the generated card header.
// Phase draft f675ec756a2f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Brainbite
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            sequence(&[
                reveal(hand_of(&target_player())),
                choose(
                    you(),
                    cards_in(Zone::Hand, &target_player(), Filter::Any),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                discard_cards(those()),
            ]),
            draw(you(), 1),
        ]))])
    .card();
