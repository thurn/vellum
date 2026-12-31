// Generated from the card store by `just card header`: notes go below the end marker.
//! Serra Inquisitors {4}{W}
//! Creature — Human Cleric, 3/3
//!
//! Whenever this creature blocks or becomes blocked by one or more black creatures, this creature
//! gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerraInquisitors
    .abilities(&[
        Ability::triggered(&Trigger::blocks_or_becomes_blocked_by_one_or_more_of(
            vellum_card::Subject::This,
            &Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::BLACK),
            ]),
        ))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
