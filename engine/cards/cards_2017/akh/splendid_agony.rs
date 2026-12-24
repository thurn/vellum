// Generated from the card store by `just card header`: notes go below the end marker.
//! Splendid Agony {2}{B}
//! Instant
//!
//! Distribute two -1/-1 counters among one or two target creatures.
// End of the generated card header.
// Provisional (unread 704ddb948c55, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SplendidAgony
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature().range(1, 2))
        .effect(&distribute_counters(CounterKind::MinusOne, 2))])
    .card();
