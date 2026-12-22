// Generated from the card store by `just card header`: notes go below the end marker.
//! Splendid Agony {2}{B}
//! Instant
//!
//! Distribute two -1/-1 counters among one or two target creatures.
// End of the generated card header.
// Phase draft 704ddb948c55: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SplendidAgony
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature().range(1, 2))
        .effect(&distribute_counters(CounterKind::MinusOne, 2))])
    .card();
