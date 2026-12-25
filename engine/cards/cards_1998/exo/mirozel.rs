// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirozel {3}{U}
//! Creature — Illusion, 2/3
//!
//! Flying
//! When this creature becomes the target of a spell or ability, return this creature to its owner's
//! hand.
// End of the generated card header.
// Provisional (unread 9ce65f77e245, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mirozel
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY)
            .effect(&return_to_hand(this())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name), (2, Reference::It)])])
    .card();
