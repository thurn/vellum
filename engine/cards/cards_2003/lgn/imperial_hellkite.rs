// Generated from the card store by `just card header`: notes go below the end marker.
//! Imperial Hellkite {5}{R}{R}
//! Creature — Dragon, 6/6
//!
//! Flying
//! Morph {6}{R}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, you may search your library for a Dragon card, reveal it,
//! put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 151a45e46bd2, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImperialHellkite
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP).effect(&may(
        you(),
        &search(you(), Filter::Subtype(Subtype::Dragon), Found::RevealToHand),
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{6}{R}{R}")))])
    .card();
