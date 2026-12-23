// Generated from the card store by `just card header`: notes go below the end marker.
//! Liliana's Spoils {3}{B}
//! Sorcery
//!
//! Target opponent discards a card.
//! Look at the top five cards of your library. You may reveal a black card from among them and put
//! it into your hand. Put the rest on the bottom of your library in a random order.
// End of the generated card header.
// Phase draft 080f9b4e25f9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LilianasSpoils
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            discard(target_player(), 1),
            dig(
                you(),
                5,
                Taken::Choose(&may_reveal_into_hand(Filter::Colors(Colors::BLACK))),
                LibraryOrder::Random,
            ),
        ]))])
    .card();
