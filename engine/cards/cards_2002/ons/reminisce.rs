// Generated from the card store by `just card header`: notes go below the end marker.
//! Reminisce {2}{U}
//! Sorcery
//!
//! Target player shuffles their graveyard into their library.
// End of the generated card header.
// Provisional (unread ef0a9bc0eec1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Reminisce
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&shuffle_into(
            target_player(),
            graveyard_of(&target_player()),
        ))])
    .card();
