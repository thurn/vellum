// Generated from the card store by `just card header`: notes go below the end marker.
//! Shaleskin Bruiser {6}{R}
//! Creature — Beast, 4/4
//!
//! Trample
//! Whenever this creature attacks, it gets +3/+0 until end of turn for each other attacking Beast.
// End of the generated card header.
// Provisional (unread bb2b5376eb1a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShaleskinBruiser
    .keywords(Keywords::TRAMPLE)
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::plus_pt_by(
            &Amount::Times(
                3,
                &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Beast),
                    Filter::Attacking,
                ])))),
            ),
            &Amount::Fixed(0),
        )],
        Duration::EndOfTurn,
    ))])
    .card();
