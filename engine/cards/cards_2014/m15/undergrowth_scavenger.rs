// Generated from the card store by `just card header`: notes go below the end marker.
//! Undergrowth Scavenger {3}{G}
//! Creature — Fungus Horror, 0/0
//!
//! This creature enters with a number of +1/+1 counters on it equal to the number of creature cards
//! in all graveyards.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UndergrowthScavenger
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Count(&cards_in(Zone::Graveyard, &Players::EachPlayer, creature())),
    ))])
    .card();
