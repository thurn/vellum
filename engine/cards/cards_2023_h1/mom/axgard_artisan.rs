// Generated from the card store by `just card header`: notes go below the end marker.
//! Axgard Artisan {1}{R}
//! Creature — Dwarf Artificer, 2/1
//!
//! Whenever one or more +1/+1 counters are put on this creature for the first time each turn,
//! create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any
//! color.")
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::AxgardArtisan
    .abilities(&[Ability::triggered(
        &const { Trigger::counters_put(Some(CounterKind::PlusOne), Subject::This).batched() },
    )
    .only_if(&Condition::FirstCountersOfKindThisTurn(
        Objects::TriggeredOn,
        CounterKind::PlusOne,
    ))
    .effect(&create_tokens(you(), &crate::tokens::TREASURE, 1))])
    .card()
    .creating(&[&crate::tokens::TREASURE]);
