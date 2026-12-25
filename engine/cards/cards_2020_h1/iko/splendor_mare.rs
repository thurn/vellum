// Generated from the card store by `just card header`: notes go below the end marker.
//! Splendor Mare {2}{W}
//! Creature — Elk Unicorn, 3/3
//!
//! Lifelink
//! Cycling {1}{W} ({1}{W}, Discard this card: Draw a card.)
//! When you cycle this card, put a lifelink counter on target creature you control.
// End of the generated card header.
// Provisional (unread ce7cdbfe2376, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SplendorMare
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::cycling(mana("{1}{W}")),
        Ability::triggered(&Trigger::CYCLED)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::Lifelink, 1)),
    ])
    .card();
