// Generated from the card store by `just card header`: notes go below the end marker.
//! Mulldrifter {4}{U}
//! Creature — Elemental, 2/2
//!
//! Flying
//! When this creature enters, draw two cards.
//! Evoke {2}{U} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it
//! enters.)
// End of the generated card header.
// Provisional (unread 4f629e1fca70, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mulldrifter
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&draw(you(), 2)), Ability::evoke()])
    .casting(&[CastingOption::Evoke {
        cost: mana("{2}{U}"),
        parts: &[],
    }])
    .card();
