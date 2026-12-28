// Generated from the card store by `just card header`: notes go below the end marker.
//! Twilight Diviner {2}{B}
//! Creature — Elf Cleric, 3/3
//!
//! When this creature enters, surveil 2. (Look at the top two cards of your library, then put any
//! number of them into your graveyard and the rest on top of your library in any order.)
//! Whenever one or more other creatures you control enter, if they entered or were cast from a
//! graveyard, create a token that's a copy of one of them. This ability triggers only once each
//! turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::TwilightDiviner
    .abilities(&[
        when_enters(&surveil(you(), 2)),
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::EntersFromOrCastFrom(Zone::Graveyard),
                Subject::Another(creature_you_control()),
            )
            .batched(),
        )
        .effect(&create_copy_of_one(Objects::Carried))
        .triggers_once_each_turn(),
    ])
    .card();
