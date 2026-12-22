// Generated from the card store by `just card header`: notes go below the end marker.
//! Gix's Caress {2}{B}
//! Sorcery
//!
//! Target opponent reveals their hand. You choose a nonland card from it. That player discards that
//! card.
//! Create a tapped Powerstone token. (It's an artifact with "{T}: Add {C}. This mana can't be spent
//! to cast a nonartifact spell.")
// End of the generated card header.
// Phase draft 8c444151dcde: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::POWERSTONE;

pub static CARD: CardDef = Printed::GixsCaress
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
            create_tapped_tokens(you(), &POWERSTONE, 1),
        ]))])
    .card()
    .creating(&[&POWERSTONE]);
