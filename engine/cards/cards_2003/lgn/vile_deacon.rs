// Generated from the card store by `just card header`: notes go below the end marker.
//! Vile Deacon {2}{B}{B}
//! Creature — Human Cleric, 2/2
//!
//! Whenever this creature attacks, it gets +X/+X until end of turn, where X is the number of
//! Clerics on the battlefield.
// End of the generated card header.
// Provisional (unread 6171941a84c4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VileDeacon
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .where_x()
        .effect(&modify(
            this(),
            &[Modification::plus_pt_by(
                &Amount::Count(&permanents(Filter::Subtype(Subtype::Cleric))),
                &Amount::Count(&permanents(Filter::Subtype(Subtype::Cleric))),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
