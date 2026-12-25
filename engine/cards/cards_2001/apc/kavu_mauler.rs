// Generated from the card store by `just card header`: notes go below the end marker.
//! Kavu Mauler {4}{G}{G}
//! Creature — Kavu, 4/4
//!
//! Trample
//! Whenever this creature attacks, it gets +1/+1 until end of turn for each other attacking Kavu.
// End of the generated card header.
// Provisional (unread 5d95588451d5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KavuMauler
    .keywords(Keywords::TRAMPLE)
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::plus_pt_by(
            &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Kavu),
                Filter::Attacking,
            ])))),
            &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Kavu),
                Filter::Attacking,
            ])))),
        )],
        Duration::EndOfTurn,
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
