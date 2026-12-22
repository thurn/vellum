// Generated from the card store by `just card header`: notes go below the end marker.
//! Keldon Warcaller {1}{R}
//! Creature — Human Warrior, 2/2
//!
//! Whenever this creature attacks, put a lore counter on target Saga you control.
// End of the generated card header.
// Phase draft 8026179beeb2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeldonWarcaller
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Subtype(Subtype::Saga), Filter::Whose(&Players::You)]),
        ))
        .effect(&add_counters(target(), CounterKind::Lore, 1))])
    .card();
