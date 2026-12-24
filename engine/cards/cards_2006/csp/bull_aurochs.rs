// Generated from the card store by `just card header`: notes go below the end marker.
//! Bull Aurochs {1}{G}
//! Creature — Aurochs, 2/1
//!
//! Trample
//! Whenever this creature attacks, it gets +1/+0 until end of turn for each other attacking
//! Aurochs.
// End of the generated card header.
// Provisional (unread 844127dacec3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BullAurochs
    .keywords(Keywords::TRAMPLE)
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::plus_pt_by(
            &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Aurochs),
                Filter::Attacking,
            ])))),
            &Amount::Fixed(0),
        )],
        Duration::EndOfTurn,
    ))])
    .card();
