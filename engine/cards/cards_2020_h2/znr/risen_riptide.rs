// Generated from the card store by `just card header`: notes go below the end marker.
//! Risen Riptide {2}{U}
//! Creature — Elemental, 0/5
//!
//! Whenever you cast a kicked spell, this creature has base power and toughness 5/5 until end of
//! turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RisenRiptide
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::WasKicked)).effect(&modify(
            this(),
            &[Modification::SetBasePt(
                &Amount::Fixed(5),
                &Amount::Fixed(5),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .card();
