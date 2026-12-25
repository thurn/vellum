// Generated from the card store by `just card header`: notes go below the end marker.
//! Clear the Mind {2}{U}
//! Sorcery
//!
//! Target player shuffles their graveyard into their library.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 72f8fceef75f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClearTheMind
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            shuffle_into(target_player(), graveyard_of(&target_player())),
            draw(you(), 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
