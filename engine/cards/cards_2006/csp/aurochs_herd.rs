// Generated from the card store by `just card header`: notes go below the end marker.
//! Aurochs Herd {5}{G}
//! Creature — Aurochs, 4/4
//!
//! Trample
//! When this creature enters, you may search your library for an Aurochs card, reveal it, put it
//! into your hand, then shuffle.
//! Whenever this creature attacks, it gets +1/+0 until end of turn for each other attacking
//! Aurochs.
// End of the generated card header.
// Provisional (unread d7b0c80edf59, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AurochsHerd
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        when_enters(&may(
            you(),
            &search(
                you(),
                Filter::Subtype(Subtype::Aurochs),
                Found::RevealToHand,
            ),
        )),
        whenever_attacks(&modify(
            this(),
            &[Modification::plus_pt_by(
                &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Aurochs),
                    Filter::Attacking,
                ])))),
                &Amount::Fixed(0),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .card();
