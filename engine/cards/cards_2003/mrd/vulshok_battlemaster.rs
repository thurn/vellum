// Generated from the card store by `just card header`: notes go below the end marker.
//! Vulshok Battlemaster {4}{R}
//! Creature — Human Warrior, 2/2
//!
//! Haste
//! When this creature enters, attach all Equipment on the battlefield to it. (Control of the
//! Equipment doesn't change.)
// End of the generated card header.
// Provisional (unread 30c2a0848afb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VulshokBattlemaster
    .keywords(Keywords::HASTE)
    .abilities(&[when_enters(&attach(
        permanents(Filter::Subtype(Subtype::Equipment)),
        this(),
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
