// Generated from the card store by `just card header`: notes go below the end marker.
//! Ostracize {B}
//! Sorcery
//!
//! Target opponent reveals their hand. You choose a creature card from it. That player discards
//! that card.
// End of the generated card header.
// Phase draft 3e7f2d857c49: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ostracize
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(Zone::Hand, &target_player(), Filter::Types(Types::CREATURE)),
                Prompt::new(Purpose::Choose).most(1),
            ),
            discard_cards(those()),
        ]))])
    .card();
