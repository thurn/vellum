// Generated from the card store by `just card header`: notes go below the end marker.
//! Avian Oddity {3}{U}
//! Creature — Bird, 2/4
//!
//! Flying
//! Cycling {2}{U} ({2}{U}, Discard this card: Draw a card.)
//! When you cycle this card, put a flying counter on target creature you control.
// End of the generated card header.
// Provisional (unread b8bd509d06ea, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvianOddity
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::cycling(mana("{2}{U}")),
        Ability::triggered(&Trigger::CYCLED)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::Flying, 1)),
    ])
    .card();
