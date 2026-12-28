// Generated from the card store by `just card header`: notes go below the end marker.
//! Bamboozle {2}{U}
//! Sorcery
//!
//! Target player reveals the top four cards of their library. You choose two of those cards and put
//! them into that player's graveyard. Put the rest on top of their library in any order.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Bamboozle
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            reveal(top_of_library(&target_player(), 4)),
            choose_cards_among(you(), top_of_library(&target_player(), 4), 2),
            put_into_graveyard(those()),
            // The two that are left of the four are now the top two.
            put_into_library(
                top_of_library(&target_player(), 2),
                LibraryPosition::TopAnyOrderByController,
            ),
        ]))])
    .card();
