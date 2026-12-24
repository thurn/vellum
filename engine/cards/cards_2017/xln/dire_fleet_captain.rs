// Generated from the card store by `just card header`: notes go below the end marker.
//! Dire Fleet Captain {B}{R}
//! Creature — Orc Pirate, 2/2
//!
//! Whenever this creature attacks, it gets +1/+1 until end of turn for each other attacking Pirate.
// End of the generated card header.
// Provisional (unread 14c6e9e2f632, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DireFleetCaptain
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::plus_pt_by(
            &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Pirate),
                Filter::Attacking,
            ])))),
            &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Pirate),
                Filter::Attacking,
            ])))),
        )],
        Duration::EndOfTurn,
    ))])
    .card();
