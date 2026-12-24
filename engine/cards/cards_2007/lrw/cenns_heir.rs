// Generated from the card store by `just card header`: notes go below the end marker.
//! Cenn's Heir {1}{W}
//! Creature — Kithkin Soldier, 1/1
//!
//! Whenever this creature attacks, it gets +1/+1 until end of turn for each other attacking
//! Kithkin.
// End of the generated card header.
// Provisional (unread 7062cfc934f5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CennsHeir
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::plus_pt_by(
            &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Kithkin),
                Filter::Attacking,
            ])))),
            &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Kithkin),
                Filter::Attacking,
            ])))),
        )],
        Duration::EndOfTurn,
    ))])
    .card();
