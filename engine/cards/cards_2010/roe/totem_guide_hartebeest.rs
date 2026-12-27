// Generated from the card store by `just card header`: notes go below the end marker.
//! Totem-Guide Hartebeest {4}{W}
//! Creature — Antelope, 2/5
//!
//! When this creature enters, you may search your library for an Aura card, reveal it, put it into
//! your hand, then shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TotemGuideHartebeest
    .abilities(&[when_enters(&may(
        you(),
        &search(you(), Filter::Subtype(Subtype::Aura), Found::RevealToHand),
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
