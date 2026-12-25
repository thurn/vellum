// Generated from the card store by `just card header`: notes go below the end marker.
//! Learn from the Past {3}{U}
//! Instant
//!
//! Target player shuffles their graveyard into their library.
//! Draw a card.
// End of the generated card header.
// Provisional (unread b15d669fb0de, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LearnFromThePast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            shuffle_into(target_player(), graveyard_of(&target_player())),
            draw(you(), 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
