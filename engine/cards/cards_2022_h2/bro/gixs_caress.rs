// Generated from the card store by `just card header`: notes go below the end marker.
//! Gix's Caress {2}{B}
//! Sorcery
//!
//! Target opponent reveals their hand. You choose a nonland card from it. That player discards that
//! card.
//! Create a tapped Powerstone token. (It's an artifact with "{T}: Add {C}. This mana can't be spent
//! to cast a nonartifact spell.")
// End of the generated card header.
// Provisional (unread 660ba0f4a5eb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::POWERSTONE;

pub static CARD: CardDef = Printed::GixsCaress
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(
                    Zone::Hand,
                    &target_player(),
                    Filter::Not(&Filter::Types(Types::LAND)),
                ),
                Prompt::new(Purpose::Choose).most(1),
            ),
            discard_cards(those()),
            create_tapped_tokens(you(), &POWERSTONE, 1),
        ]))])
    .card()
    .creating(&[&POWERSTONE]);
