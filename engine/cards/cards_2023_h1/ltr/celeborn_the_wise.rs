// Generated from the card store by `just card header`: notes go below the end marker.
//! Celeborn the Wise {3}{G}
//! Legendary Creature — Elf Noble, 3/3
//!
//! Whenever you attack with one or more Elves, scry 1.
//! Whenever you scry, Celeborn gets +1/+1 until end of turn for each card looked at while scrying
//! this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SCRY_TRIGGER: Trigger = Trigger::scries(Players::You);
const PUMP_BY_SCRY: [Modification; 1] =
    [Modification::plus_pt_by(&Amount::Carried, &Amount::Carried)];

pub static CARD: CardDef = Printed::CelebornTheWise
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::attack_with(
                    Players::You,
                    Filter::Subtype(Subtype::Elf),
                    Declared::at_least(1),
                )
            },
        )
        .effect(&scry(you(), 1)),
        Ability::triggered(&SCRY_TRIGGER).effect(&modify(
            this(),
            &PUMP_BY_SCRY,
            Duration::EndOfTurn,
        )),
    ])
    .card();
