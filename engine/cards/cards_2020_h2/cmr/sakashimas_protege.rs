// Generated from the card store by `just card header`: notes go below the end marker.
//! Sakashima's Protege {4}{U}{U}
//! Creature — Shapeshifter, 3/1
//!
//! Flash
//! Cascade (When you cast this spell, exile cards from the top of your library until you exile a
//! nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards
//! on the bottom in a random order.)
//! You may have this creature enter as a copy of any permanent that entered this turn.
// End of the generated card header.
// Provisional (unread 88f62c197907, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SakashimasProtege
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::cascade(),
        Ability::replacing(&Replacement::enter_as_copy(&Filter::EnteredThisTurn, None)),
    ])
    .card();
