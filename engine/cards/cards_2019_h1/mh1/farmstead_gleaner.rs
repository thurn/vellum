// Generated from the card store by `just card header`: notes go below the end marker.
//! Farmstead Gleaner {3}
//! Artifact Creature — Scarecrow, 2/2
//!
//! This creature doesn't untap during your untap step.
//! {2}, {Q}: Put a +1/+1 counter on this creature. ({Q} is the untap symbol.)
// End of the generated card header.
// Phase draft 374e20571030: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FarmsteadGleaner
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        }),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::UNTAP])).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
