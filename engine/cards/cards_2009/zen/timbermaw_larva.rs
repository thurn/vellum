// Generated from the card store by `just card header`: notes go below the end marker.
//! Timbermaw Larva {3}{G}
//! Creature — Beast, 2/2
//!
//! Whenever this creature attacks, it gets +1/+1 until end of turn for each Forest you control.
// End of the generated card header.
// Provisional (unread 4643afff2708, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TimbermawLarva
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::plus_pt_by(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Forest),
                Filter::Whose(&Players::You),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Forest),
                Filter::Whose(&Players::You),
            ]))),
        )],
        Duration::EndOfTurn,
    ))])
    .card();
