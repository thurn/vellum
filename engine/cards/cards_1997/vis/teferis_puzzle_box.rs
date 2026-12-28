// Generated from the card store by `just card header`: notes go below the end marker.
//! Teferi's Puzzle Box {4}
//! Artifact
//!
//! At the beginning of each player's draw step, that player puts the cards in their hand on the
//! bottom of their library in any order, then draws that many cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TeferisPuzzleBox
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Draw, Players::EachPlayer)).effect(&sequence(
            &[
                put_into_library(
                    cards_in(Zone::Hand, &that_player(), Filter::Any),
                    LibraryPosition::BottomAnyOrder,
                ),
                Effect::Draw {
                    player: that_player(),
                    count: Amount::ThatMany,
                },
            ],
        )),
    ])
    .card();
