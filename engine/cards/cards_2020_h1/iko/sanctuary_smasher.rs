// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanctuary Smasher {4}{R}{R}
//! Creature — Rhino Beast, 6/4
//!
//! First strike
//! Cycling {2}{R} ({2}{R}, Discard this card: Draw a card.)
//! When you cycle this card, put a first strike counter on target creature you control.
// End of the generated card header.
// Provisional (unread 12d84af09c26, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SanctuarySmasher
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::cycling(mana("{2}{R}")),
        Ability::triggered(&Trigger::CYCLED)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::FirstStrike, 1)),
    ])
    .card();
