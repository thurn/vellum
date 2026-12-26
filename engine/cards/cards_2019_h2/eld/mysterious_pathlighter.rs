// Generated from the card store by `just card header`: notes go below the end marker.
//! Mysterious Pathlighter {2}{W}
//! Creature — Faerie, 2/2
//!
//! Flying
//! Each creature you control that has an Adventure enters with an additional +1/+1 counter on it.
//! (It doesn't need to have gone on the adventure first.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ADVENTURE_CREATURES: Filter =
    Filter::All(&[creature(), Filter::HasAdventure, yours()]);

pub static CARD: CardDef = Printed::MysteriousPathlighter
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::replacing(
        &Replacement::others_enter_with_counters(
            &ADVENTURE_CREATURES,
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        ),
    )])
    .card();
