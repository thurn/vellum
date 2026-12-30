// Generated from the card store by `just card header`: notes go below the end marker.
//! Harper Recruiter {2}{W}
//! Creature — Human Warrior, 3/1
//!
//! Flying
//! Whenever this creature attacks, look at the top four cards of your library. You may reveal a
//! Cleric card, a Rogue card, a Warrior card, and/or a Wizard card from among them and put those
//! cards into your hand. Put the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HarperRecruiter
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&dig(
        you(),
        4,
        Taken::OneOfEachLooked(&Filter::PARTY_MEMBER),
        LibraryOrder::Random,
    ))])
    .wordings(&[Wording::of(0).refers(&[(2, Reference::That(ReferenceNoun::Card))])])
    .card();
