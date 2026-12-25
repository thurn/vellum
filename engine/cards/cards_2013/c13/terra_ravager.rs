// Generated from the card store by `just card header`: notes go below the end marker.
//! Terra Ravager {2}{R}{R}
//! Creature — Elemental Beast, 0/4
//!
//! Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the number of lands
//! defending player controls.
// End of the generated card header.
// Provisional (unread 5f6fa9c3f11f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TerraRavager
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .where_x()
        .effect(&modify(
            this(),
            &[Modification::plus_pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::DefendingPlayer),
                ]))),
                &Amount::Fixed(0),
            )],
            Duration::EndOfTurn,
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
