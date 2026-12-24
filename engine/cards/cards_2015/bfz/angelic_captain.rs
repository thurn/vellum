// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelic Captain {3}{R}{W}
//! Creature — Angel Ally, 4/3
//!
//! Flying
//! Whenever this creature attacks, it gets +1/+1 until end of turn for each other attacking Ally.
// End of the generated card header.
// Provisional (unread e7828cc9a3e7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelicCaptain
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::plus_pt_by(
            &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Ally),
                Filter::Attacking,
            ])))),
            &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Ally),
                Filter::Attacking,
            ])))),
        )],
        Duration::EndOfTurn,
    ))])
    .card();
