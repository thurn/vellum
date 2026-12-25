// Generated from the card store by `just card header`: notes go below the end marker.
//! Undying Beast {3}{B}
//! Creature — Beast, 3/2
//!
//! When this creature dies, put it on top of its owner's library.
// End of the generated card header.
// Provisional (unread 42c92d705601, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UndyingBeast
    .abilities(
        &[Ability::triggered(&Trigger::DIES).effect(&put_into_library(
            that_card_from_your_graveyard(),
            LibraryPosition::Top,
        ))],
    )
    .card();
