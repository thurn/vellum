// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain Sisay {2}{G}{W}
//! Legendary Creature — Human Soldier, 2/2
//!
//! {T}: Search your library for a legendary card, reveal that card, put it into your hand, then
//! shuffle.
// End of the generated card header.
// Provisional (unread 55a63aedf6fc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaptainSisay
    .abilities(&[Ability::activated(Cost::TAP).effect(&search(
        you(),
        Filter::Supertypes(Supertypes::LEGENDARY),
        Found::RevealToHand,
    ))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Card)),
        (1, Reference::It),
    ])])
    .card();
