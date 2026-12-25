// Generated from the card store by `just card header`: notes go below the end marker.
//! Burning Sun Cavalry {1}{R}
//! Creature — Human Knight, 2/2
//!
//! Whenever this creature attacks or blocks while you control a Dinosaur, this creature gets +1/+1
//! until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurningSunCavalry
    .abilities(&[
        Ability::triggered(&const { Trigger::ATTACKS.also(&Trigger::BLOCKS) })
            .triggers_while(&exists(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Dinosaur),
                yours(),
            ]))))
            .effect(&modify(
                this(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
