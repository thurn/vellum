// Generated from the card store by `just card header`: notes go below the end marker.
//! Stinging Shot {G}
//! Instant
//!
//! Put three -1/-1 counters on target creature with flying.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 18bcd38e338d, rulings, ui): `just set debt` says what is left to settle.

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
