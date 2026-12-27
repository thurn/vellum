// Generated from the card store by `just card header`: notes go below the end marker.
//! Reaper of Sheoldred {4}{B}
//! Creature — Phyrexian Horror, 2/5
//!
//! Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in
//! the form of poison counters.)
//! Whenever a source deals damage to this creature, that source's controller gets a poison counter.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReaperOfSheoldred
    .keywords(Keywords::INFECT)
    .abilities(
        &[Ability::triggered(&Trigger::is_dealt_damage_by_each_source(
            vellum_card::Subject::This,
            false,
        ))
        .effect(&add_player_counters(
            Players::ControllerOf(Objects::TriggeredOn),
            CounterKind::Poison,
            1,
        ))],
    )
    .card();
