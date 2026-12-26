// Generated from the card store by `just card header`: notes go below the end marker.
//! Doublecast {R}{R}
//! Sorcery
//!
//! When you next cast an instant or sorcery spell this turn, copy that spell. You may choose new
//! targets for the copy.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Doublecast
    .abilities(&[
        Ability::spell().effect(&delay(1)),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()).next_this_turn())
            .effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .card();
