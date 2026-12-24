// Generated from the card store by `just card header`: notes go below the end marker.
//! Manaplasm {2}{G}
//! Creature — Ooze, 1/1
//!
//! Whenever you cast a spell, this creature gets +X/+X until end of turn, where X is that spell's
//! mana value.
// End of the generated card header.
// Provisional (unread 7470e22771d0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Manaplasm
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any))
            .where_x()
            .effect(&modify(
                this(),
                &[Modification::plus_pt_by(
                    &Amount::ManaValue(Objects::TriggeredOn),
                    &Amount::ManaValue(Objects::TriggeredOn),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card();
