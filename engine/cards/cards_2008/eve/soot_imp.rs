// Generated from the card store by `just card header`: notes go below the end marker.
//! Soot Imp {1}{B}{B}
//! Creature — Imp, 1/2
//!
//! Flying
//! Whenever a player casts a nonblack spell, that player loses 1 life.
// End of the generated card header.
// Provisional (unread 411d0ee14fd6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SootImp
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::casts(
                each_player(),
                const { Filter::Not(&Filter::Colors(Colors::BLACK)) },
            )
        },
    )
    .effect(&lose_life(that_player(), 1))])
    .card();
