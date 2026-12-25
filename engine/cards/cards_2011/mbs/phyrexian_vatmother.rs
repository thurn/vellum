// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Vatmother {2}{B}{B}
//! Creature — Phyrexian Horror, 4/5
//!
//! Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in
//! the form of poison counters.)
//! At the beginning of your upkeep, you get a poison counter.
// End of the generated card header.
// Provisional (unread da308f723984, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianVatmother
    .keywords(Keywords::INFECT)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&add_player_counters(you(), CounterKind::Poison, 1)),
    ])
    .card();
