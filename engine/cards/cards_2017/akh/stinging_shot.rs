// Generated from the card store by `just card header`: notes go below the end marker.
//! Stinging Shot {G}
//! Instant
//!
//! Put three -1/-1 counters on target creature with flying.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 18bcd38e338d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StingingShot
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::MinusOne, 3)),
        Ability::cycling(mana("{2}")),
    ])
    .card();
