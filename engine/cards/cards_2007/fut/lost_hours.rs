// Generated from the card store by `just card header`: notes go below the end marker.
//! Lost Hours {1}{B}
//! Sorcery
//!
//! Target player reveals their hand. You choose a nonland card from it. That player puts that card
//! into their library third from the top.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LostHours
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(Zone::Hand, &target_player(), nonland()),
                Prompt::new(Purpose::Choose).most(1),
            ),
            put_into_library(those(), LibraryPosition::FromTop(3)),
        ]))])
    .card();
